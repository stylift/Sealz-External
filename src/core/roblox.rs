// CFRAME LIB (CHATGPT made ts). im too dumbass to make this.

use core::ops::{Add, Mul, Sub};
use glam::{EulerRot, Mat3, Mat4, Quat, Vec3};
const EPSILON: f32 = 1.0e-6;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RotationOrder {
    #[default]
    XYZ,
    YXZ,
    ZXY,
    XZY,
    YZX,
    ZYX,
}

impl RotationOrder {
    fn glam_order(self) -> EulerRot {
        match self {
            Self::XYZ => EulerRot::XYZEx,
            Self::YXZ => EulerRot::YXZEx,
            Self::ZXY => EulerRot::ZXYEx,
            Self::XZY => EulerRot::XZYEx,
            Self::YZX => EulerRot::YZXEx,
            Self::ZYX => EulerRot::ZYXEx,
        }
    }

    fn sequence_angles(self, rx: f32, ry: f32, rz: f32) -> (f32, f32, f32) {
        match self {
            Self::XYZ => (rx, ry, rz),
            Self::YXZ => (ry, rx, rz),
            Self::ZXY => (rz, rx, ry),
            Self::XZY => (rx, rz, ry),
            Self::YZX => (ry, rz, rx),
            Self::ZYX => (rz, ry, rx),
        }
    }

    fn named_angles(self, a: f32, b: f32, c: f32) -> (f32, f32, f32) {
        match self {
            Self::XYZ => (a, b, c),
            Self::YXZ => (b, a, c),
            Self::ZXY => (b, c, a),
            Self::XZY => (a, c, b),
            Self::YZX => (c, a, b),
            Self::ZYX => (c, b, a),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CFrame {
    position: Vec3,
    rotation: Quat,
}

impl Default for CFrame {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl CFrame {
    pub const IDENTITY: Self = Self {
        position: Vec3::ZERO,
        rotation: Quat::IDENTITY,
    };

    pub const fn new(position: Vec3) -> Self {
        Self { position, rotation: Quat::IDENTITY }
    }

    pub const fn from_xyz(x: f32, y: f32, z: f32) -> Self {
        Self::new(Vec3::new(x, y, z))
    }

    pub fn from_position_rotation(position: Vec3, rotation: Quat) -> Self {
        Self {
            position,
            rotation: normalized_quat_or_identity(rotation),
        }
    }

    pub fn from_quaternion_components(
        x: f32,
        y: f32,
        z: f32,
        qx: f32,
        qy: f32,
        qz: f32,
        qw: f32,
    ) -> Self {
        Self::from_position_rotation(Vec3::new(x, y, z), Quat::from_xyzw(qx, qy, qz, qw))
    }

    pub fn from_components(
        x: f32, y: f32, z: f32,
        r00: f32, r01: f32, r02: f32,
        r10: f32, r11: f32, r12: f32,
        r20: f32, r21: f32, r22: f32,
    ) -> Self {
        let position = Vec3::new(x, y, z);
        let x_axis = Vec3::new(r00, r10, r20);
        let y_axis = Vec3::new(r01, r11, r21);
        let z_axis = Vec3::new(r02, r12, r22);
        Self::from_matrix(position, x_axis, y_axis, z_axis)
    }

    pub fn from_matrix(position: Vec3, x_axis: Vec3, y_axis: Vec3, z_axis: Vec3) -> Self {
        let (x, y, z) = orthonormal_basis(x_axis, y_axis, z_axis);
        let matrix = Mat3::from_cols(x, y, z);
        Self::from_position_rotation(position, Quat::from_mat3(&matrix))
    }

    pub fn from_matrix_xy(position: Vec3, x_axis: Vec3, y_axis: Vec3) -> Self {
        Self::from_matrix(position, x_axis, y_axis, x_axis.cross(y_axis))
    }

    pub fn look_at(position: Vec3, target: Vec3, up: Vec3) -> Self {
        let forward = normalized_or(target - position, -Vec3::Z);
        let up_hint = normalized_or(up, Vec3::Y);
        let mut right = forward.cross(up_hint);

        if right.length_squared() <= EPSILON * EPSILON {
            let fallback_up = if forward.y.abs() < 0.999 { Vec3::Y } else { Vec3::X };
            right = forward.cross(fallback_up);
        }
        right = normalized_or(right, Vec3::X);
        let corrected_up = normalized_or(right.cross(forward), Vec3::Y);
        let back = -forward;
        Self::from_matrix(position, right, corrected_up, back)
    }

    pub fn look_at_y(position: Vec3, target: Vec3) -> Self {
        Self::look_at(position, target, Vec3::Y)
    }

    pub fn look_along(position: Vec3, direction: Vec3, up: Vec3) -> Self {
        Self::look_at(position, position + direction, up)
    }

    pub fn from_euler_angles_xyz(rx: f32, ry: f32, rz: f32) -> Self {
        Self::from_euler(rx, ry, rz, RotationOrder::XYZ)
    }

    pub fn from_euler_angles_yxz(rx: f32, ry: f32, rz: f32) -> Self {
        Self::from_euler(rx, ry, rz, RotationOrder::YXZ)
    }

    pub fn angles(rx: f32, ry: f32, rz: f32) -> Self {
        Self::from_euler_angles_xyz(rx, ry, rz)
    }

    pub fn from_euler(rx: f32, ry: f32, rz: f32, order: RotationOrder) -> Self {
        let (a, b, c) = order.sequence_angles(rx, ry, rz);
        let rotation = Quat::from_euler(order.glam_order(), a, b, c);
        Self::from_position_rotation(Vec3::ZERO, rotation)
    }

    pub fn from_orientation(rx: f32, ry: f32, rz: f32) -> Self {
        Self::from_euler_angles_yxz(rx, ry, rz)
    }

    pub fn from_axis_angle(axis: Vec3, angle: f32) -> Self {
        let Some(axis) = try_normalize(axis) else {
            return Self::IDENTITY;
        };
        Self::from_position_rotation(Vec3::ZERO, Quat::from_axis_angle(axis, angle))
    }

    pub fn from_rotation_between_vectors(from: Vec3, to: Vec3) -> Self {
        let (Some(from), Some(to)) = (try_normalize(from), try_normalize(to)) else {
            return Self::IDENTITY;
        };
        Self::from_position_rotation(Vec3::ZERO, Quat::from_rotation_arc(from, to))
    }

    pub const fn position(self) -> Vec3 { self.position }
    pub const fn rotation(self) -> Quat { self.rotation }
    pub const fn x(self) -> f32 { self.position.x }
    pub const fn y(self) -> f32 { self.position.y }
    pub const fn z(self) -> f32 { self.position.z }

    pub fn rotation_only(self) -> Self {
        Self { position: Vec3::ZERO, rotation: self.rotation }
    }

    pub fn right_vector(self) -> Vec3 { self.rotation * Vec3::X }
    pub fn up_vector(self) -> Vec3 { self.rotation * Vec3::Y }
    pub fn look_vector(self) -> Vec3 { self.rotation * -Vec3::Z }
    pub fn x_vector(self) -> Vec3 { self.rotation * Vec3::X }
    pub fn y_vector(self) -> Vec3 { self.rotation * Vec3::Y }
    pub fn z_vector(self) -> Vec3 { self.rotation * Vec3::Z }

    pub fn point_to_world_space(self, point: Vec3) -> Vec3 {
        self.position + self.rotation * point
    }

    pub fn point_to_object_space(self, point: Vec3) -> Vec3 {
        self.rotation.conjugate() * (point - self.position)
    }

    pub fn vector_to_world_space(self, vector: Vec3) -> Vec3 {
        self.rotation * vector
    }

    pub fn vector_to_object_space(self, vector: Vec3) -> Vec3 {
        self.rotation.conjugate() * vector
    }

    pub fn to_world_space(self, local: Self) -> Self { self * local }

    pub fn to_object_space(self, world: Self) -> Self { self.inverse() * world }

    pub fn inverse(self) -> Self {
        let inverse_rotation = self.rotation.conjugate();
        Self {
            position: inverse_rotation * -self.position,
            rotation: inverse_rotation,
        }
    }

    pub fn lerp(self, goal: Self, alpha: f32) -> Self {
        Self {
            position: self.position.lerp(goal.position, alpha),
            rotation: normalized_quat_or_identity(self.rotation.slerp(goal.rotation, alpha)),
        }
    }

    pub fn orthonormalize(self) -> Self {
        let m = Mat3::from_quat(self.rotation);
        Self::from_matrix(self.position, m.x_axis, m.y_axis, m.z_axis)
    }

    pub fn to_axis_angle(self) -> (Vec3, f32) {
        let (axis, angle) = self.rotation.to_axis_angle();
        if angle.abs() <= EPSILON { (Vec3::X, 0.0) } else { (axis, angle) }
    }

    pub fn to_euler_angles_xyz(self) -> (f32, f32, f32) {
        self.to_euler(RotationOrder::XYZ)
    }

    pub fn to_euler_angles_yxz(self) -> (f32, f32, f32) {
        self.to_euler(RotationOrder::YXZ)
    }

    pub fn to_euler(self, order: RotationOrder) -> (f32, f32, f32) {
        let (a, b, c) = self.rotation.to_euler(order.glam_order());
        order.named_angles(a, b, c)
    }

    pub fn to_orientation(self) -> (f32, f32, f32) {
        self.to_euler_angles_yxz()
    }

    pub fn get_components(self) -> [f32; 12] {
        let m = Mat3::from_quat(self.rotation);
        [
            self.position.x, self.position.y, self.position.z,
            m.x_axis.x, m.y_axis.x, m.z_axis.x,
            m.x_axis.y, m.y_axis.y, m.z_axis.y,
            m.x_axis.z, m.y_axis.z, m.z_axis.z,
        ]
    }

    pub fn to_mat4(self) -> Mat4 {
        Mat4::from_rotation_translation(self.rotation, self.position)
    }

    pub fn fuzzy_eq(self, other: Self, epsilon: f32) -> bool {
        if epsilon < 0.0 { return false; }
        let position_close = self.position.distance_squared(other.position) <= epsilon * epsilon;
        let rotation_close = 1.0 - self.rotation.dot(other.rotation).abs().clamp(0.0, 1.0) <= epsilon;
        position_close && rotation_close
    }

    pub fn angle_between(self, other: Self) -> f32 {
        2.0 * self.rotation.dot(other.rotation).abs().clamp(0.0, 1.0).acos()
    }
}

#[allow(non_snake_case)]
impl CFrame {
    pub const fn identity() -> Self { Self::IDENTITY }
    pub fn Inverse(self) -> Self { self.inverse() }
    pub fn Lerp(self, goal: Self, alpha: f32) -> Self { self.lerp(goal, alpha) }
    pub fn Orthonormalize(self) -> Self { self.orthonormalize() }
    pub fn ToWorldSpace(self, local: Self) -> Self { self.to_world_space(local) }
    pub fn ToObjectSpace(self, world: Self) -> Self { self.to_object_space(world) }
    pub fn PointToWorldSpace(self, point: Vec3) -> Vec3 { self.point_to_world_space(point) }
    pub fn PointToObjectSpace(self, point: Vec3) -> Vec3 { self.point_to_object_space(point) }
    pub fn VectorToWorldSpace(self, vector: Vec3) -> Vec3 { self.vector_to_world_space(vector) }
    pub fn VectorToObjectSpace(self, vector: Vec3) -> Vec3 { self.vector_to_object_space(vector) }
    pub fn GetComponents(self) -> (f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32) {
        let c = self.get_components();
        (c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], c[8], c[9], c[10], c[11])
    }
    pub fn ToEulerAnglesXYZ(self) -> (f32, f32, f32) { self.to_euler_angles_xyz() }
    pub fn ToEulerAnglesYXZ(self) -> (f32, f32, f32) { self.to_euler_angles_yxz() }
    pub fn ToOrientation(self) -> (f32, f32, f32) { self.to_orientation() }
    pub fn ToAxisAngle(self) -> (Vec3, f32) { self.to_axis_angle() }
    pub fn FuzzyEq(self, other: Self, epsilon: f32) -> bool { self.fuzzy_eq(other, epsilon) }
    pub fn AngleBetween(self, other: Self) -> f32 { self.angle_between(other) }
    pub fn LookAt(position: Vec3, target: Vec3, up: Vec3) -> Self { Self::look_at(position, target, up) }
    pub fn LookAlong(position: Vec3, direction: Vec3, up: Vec3) -> Self { Self::look_along(position, direction, up) }
    pub fn FromMatrix(position: Vec3, x_axis: Vec3, y_axis: Vec3, z_axis: Vec3) -> Self {
        Self::from_matrix(position, x_axis, y_axis, z_axis)
    }
    pub fn FromEulerAnglesXYZ(rx: f32, ry: f32, rz: f32) -> Self { Self::from_euler_angles_xyz(rx, ry, rz) }
    pub fn FromEulerAnglesYXZ(rx: f32, ry: f32, rz: f32) -> Self { Self::from_euler_angles_yxz(rx, ry, rz) }
    pub fn Angles(rx: f32, ry: f32, rz: f32) -> Self { Self::angles(rx, ry, rz) }
    pub fn FromOrientation(rx: f32, ry: f32, rz: f32) -> Self { Self::from_orientation(rx, ry, rz) }
    pub fn FromAxisAngle(axis: Vec3, angle: f32) -> Self { Self::from_axis_angle(axis, angle) }
    pub fn FromRotationBetweenVectors(from: Vec3, to: Vec3) -> Self {
        Self::from_rotation_between_vectors(from, to)
    }
}

impl Mul for CFrame {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            position: self.position + self.rotation * rhs.position,
            rotation: normalized_quat_or_identity(self.rotation * rhs.rotation),
        }
    }
}

impl Mul<Vec3> for CFrame {
    type Output = Vec3;

    fn mul(self, rhs: Vec3) -> Self::Output { self.point_to_world_space(rhs) }
}

impl Add<Vec3> for CFrame {
    type Output = Self;
    fn add(self, rhs: Vec3) -> Self::Output { Self { position: self.position + rhs, ..self } }
}

impl Sub<Vec3> for CFrame {
    type Output = Self;
    fn sub(self, rhs: Vec3) -> Self::Output { Self { position: self.position - rhs, ..self } }
}

impl From<Vec3> for CFrame {
    fn from(position: Vec3) -> Self { Self::new(position) }
}

impl From<(Vec3, Quat)> for CFrame {
    fn from((position, rotation): (Vec3, Quat)) -> Self {
        Self::from_position_rotation(position, rotation)
    }
}

fn normalized_quat_or_identity(q: Quat) -> Quat {
    let length_squared = q.length_squared();
    if length_squared.is_finite() && length_squared > EPSILON * EPSILON {
        q / length_squared.sqrt()
    } else {
        Quat::IDENTITY
    }
}

fn try_normalize(v: Vec3) -> Option<Vec3> {
    let length_squared = v.length_squared();
    if length_squared.is_finite() && length_squared > EPSILON * EPSILON {
        Some(v / length_squared.sqrt())
    } else {
        None
    }
}

fn normalized_or(v: Vec3, fallback: Vec3) -> Vec3 {
    try_normalize(v).unwrap_or(fallback)
}

fn orthonormal_basis(x_axis: Vec3, y_axis: Vec3, z_axis: Vec3) -> (Vec3, Vec3, Vec3) {
    let x = normalized_or(x_axis, Vec3::X);
    let mut y = y_axis - x * x.dot(y_axis);
    if y.length_squared() <= EPSILON * EPSILON || !y.length_squared().is_finite() {
        let seed = if x.y.abs() < 0.999 { Vec3::Y } else { Vec3::Z };
        y = seed - x * x.dot(seed);
    }
    y = normalized_or(y, Vec3::Y);
    let mut z = normalized_or(x.cross(y), Vec3::Z);

    if z_axis.length_squared() > EPSILON * EPSILON && z_axis.is_finite() && z.dot(z_axis) < 0.0 {
        y = -y;
        z = -z;
    }
    y = normalized_or(z.cross(x), y);
    (x, y, z)
}