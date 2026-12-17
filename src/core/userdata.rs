// CFRAME , VECTOR3, VECTOR2, COLOR3 LIB (PURE VIBECODE BY CHATGPT). im lazy

use glam::{EulerRot, Mat3, Quat, Vec2 as GVec2, Vec3 as GVec3};
use mlua::{AnyUserData, Error, Lua, MetaMethod, Result, UserData, UserDataFields, UserDataMethods, Value, Variadic};
use std::ops::{Add, Div, Mul, Neg, Sub};

fn bad_arg(message: impl Into<String>) -> Error {
    Error::RuntimeError(message.into())
}

fn number(value: &Value) -> Result<f32> {
    match value {
        Value::Number(n) => Ok(*n as f32),
        Value::Integer(n) => Ok(*n as f32),
        _ => Err(bad_arg("expected a number")),
    }
}

fn expect_userdata<T: UserData + Copy + 'static>(value: &Value, name: &str) -> Result<T> {
    match value {
        Value::UserData(data) if data.is::<T>() => Ok(*data.borrow::<T>()?),
        _ => Err(bad_arg(format!("expected {name} userdata"))),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32,
}

impl Vector2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0 };
    pub const X_AXIS: Self = Self { x: 1.0, y: 0.0 };
    pub const Y_AXIS: Self = Self { x: 0.0, y: 1.0 };

    pub const fn new(x: f32, y: f32) -> Self { Self { x, y } }
    fn as_glam(self) -> GVec2 { GVec2::new(self.x, self.y) }
    fn from_glam(v: GVec2) -> Self { Self::new(v.x, v.y) }
    pub fn magnitude(self) -> f32 { self.as_glam().length() }
    pub fn unit(self) -> Self {
        let len = self.magnitude();
        if len > 0.0 { self / len } else { Self::ZERO }
    }
    pub fn dot(self, rhs: Self) -> f32 { self.as_glam().dot(rhs.as_glam()) }
    pub fn lerp(self, rhs: Self, alpha: f32) -> Self {
        Self::from_glam(self.as_glam().lerp(rhs.as_glam(), alpha))
    }
}

impl Add for Vector2 { type Output = Self; fn add(self, r: Self) -> Self { Self::new(self.x + r.x, self.y + r.y) } }
impl Sub for Vector2 { type Output = Self; fn sub(self, r: Self) -> Self { Self::new(self.x - r.x, self.y - r.y) } }
impl Mul<f32> for Vector2 { type Output = Self; fn mul(self, r: f32) -> Self { Self::new(self.x * r, self.y * r) } }
impl Mul for Vector2 { type Output = Self; fn mul(self, r: Self) -> Self { Self::new(self.x * r.x, self.y * r.y) } }
impl Div<f32> for Vector2 { type Output = Self; fn div(self, r: f32) -> Self { Self::new(self.x / r, self.y / r) } }
impl Div for Vector2 { type Output = Self; fn div(self, r: Self) -> Self { Self::new(self.x / r.x, self.y / r.y) } }
impl Neg for Vector2 { type Output = Self; fn neg(self) -> Self { Self::new(-self.x, -self.y) } }

impl UserData for Vector2 {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("X", |_, s| Ok(s.x));
        f.add_field_method_get("Y", |_, s| Ok(s.y));
        f.add_field_method_get("x", |_, s| Ok(s.x));
        f.add_field_method_get("y", |_, s| Ok(s.y));
        f.add_field_method_get("Magnitude", |_, s| Ok(s.magnitude()));
        f.add_field_method_get("Unit", |_, s| Ok(s.unit()));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("Dot", |_, s, rhs: AnyUserData| Ok(s.dot(*rhs.borrow::<Vector2>()?)));
        m.add_method("Lerp", |_, s, (rhs, alpha): (AnyUserData, f64)| {
            Ok(s.lerp(*rhs.borrow::<Vector2>()?, alpha as f32))
        });
        m.add_meta_method(MetaMethod::Add, |_, s, rhs: Value| Ok(*s + expect_userdata::<Vector2>(&rhs, "Vector2")?));
        m.add_meta_method(MetaMethod::Sub, |_, s, rhs: Value| Ok(*s - expect_userdata::<Vector2>(&rhs, "Vector2")?));
        m.add_meta_method(MetaMethod::Mul, |_, s, rhs: Value| match rhs {
            Value::Integer(n) => Ok(*s * n as f32),
            Value::Number(n) => Ok(*s * n as f32),
            Value::UserData(d) if d.is::<Vector2>() => Ok(*s * *d.borrow::<Vector2>()?),
            _ => Err(bad_arg("Vector2 multiplication expects a number or Vector2")),
        });
        m.add_meta_method(MetaMethod::Div, |_, s, rhs: Value| match rhs {
            Value::Integer(n) => Ok(*s / n as f32),
            Value::Number(n) => Ok(*s / n as f32),
            Value::UserData(d) if d.is::<Vector2>() => Ok(*s / *d.borrow::<Vector2>()?),
            _ => Err(bad_arg("Vector2 division expects a number or Vector2")),
        });
        m.add_meta_method(MetaMethod::Unm, |_, s, ()| Ok(-*s));
        m.add_meta_method(MetaMethod::Eq, |_, s, rhs: Value| {
            if let Value::UserData(d) = rhs {
                if d.is::<Vector2>() { return Ok(*d.borrow::<Vector2>()? == *s); }
            }
            Ok(false)
        });
        m.add_meta_method(MetaMethod::ToString, |_, s, ()| Ok(format!("Vector2({}, {})", s.x, s.y)));
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vector3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0, z: 1.0 };
    pub const X_AXIS: Self = Self { x: 1.0, y: 0.0, z: 0.0 };
    pub const Y_AXIS: Self = Self { x: 0.0, y: 1.0, z: 0.0 };
    pub const Z_AXIS: Self = Self { x: 0.0, y: 0.0, z: 1.0 };

    pub const fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    fn as_glam(self) -> GVec3 { GVec3::new(self.x, self.y, self.z) }
    fn from_glam(v: GVec3) -> Self { Self::new(v.x, v.y, v.z) }
    pub fn magnitude(self) -> f32 { self.as_glam().length() }
    pub fn unit(self) -> Self {
        let len = self.magnitude();
        if len > 0.0 { self / len } else { Self::ZERO }
    }
    pub fn dot(self, rhs: Self) -> f32 { self.as_glam().dot(rhs.as_glam()) }
    pub fn cross(self, rhs: Self) -> Self { Self::from_glam(self.as_glam().cross(rhs.as_glam())) }
    pub fn lerp(self, rhs: Self, alpha: f32) -> Self {
        Self::from_glam(self.as_glam().lerp(rhs.as_glam(), alpha))
    }
}

impl Add for Vector3 { type Output = Self; fn add(self, r: Self) -> Self { Self::new(self.x + r.x, self.y + r.y, self.z + r.z) } }
impl Sub for Vector3 { type Output = Self; fn sub(self, r: Self) -> Self { Self::new(self.x - r.x, self.y - r.y, self.z - r.z) } }
impl Mul<f32> for Vector3 { type Output = Self; fn mul(self, r: f32) -> Self { Self::new(self.x * r, self.y * r, self.z * r) } }
impl Mul for Vector3 { type Output = Self; fn mul(self, r: Self) -> Self { Self::new(self.x * r.x, self.y * r.y, self.z * r.z) } }
impl Div<f32> for Vector3 { type Output = Self; fn div(self, r: f32) -> Self { Self::new(self.x / r, self.y / r, self.z / r) } }
impl Div for Vector3 { type Output = Self; fn div(self, r: Self) -> Self { Self::new(self.x / r.x, self.y / r.y, self.z / r.z) } }
impl Neg for Vector3 { type Output = Self; fn neg(self) -> Self { Self::new(-self.x, -self.y, -self.z) } }

impl UserData for Vector3 {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("X", |_, s| Ok(s.x));
        f.add_field_method_get("Y", |_, s| Ok(s.y));
        f.add_field_method_get("Z", |_, s| Ok(s.z));
        f.add_field_method_get("x", |_, s| Ok(s.x));
        f.add_field_method_get("y", |_, s| Ok(s.y));
        f.add_field_method_get("z", |_, s| Ok(s.z));
        f.add_field_method_get("Magnitude", |_, s| Ok(s.magnitude()));
        f.add_field_method_get("Unit", |_, s| Ok(s.unit()));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("Dot", |_, s, rhs: AnyUserData| Ok(s.dot(*rhs.borrow::<Vector3>()?)));
        m.add_method("Cross", |_, s, rhs: AnyUserData| Ok(s.cross(*rhs.borrow::<Vector3>()?)));
        m.add_method("Lerp", |_, s, (rhs, alpha): (AnyUserData, f64)| {
            Ok(s.lerp(*rhs.borrow::<Vector3>()?, alpha as f32))
        });
        m.add_method("Angle", |_, s, rhs: AnyUserData| {
            let rhs = *rhs.borrow::<Vector3>()?;
            let denom = s.magnitude() * rhs.magnitude();
            Ok(if denom == 0.0 { 0.0 } else { (s.dot(rhs) / denom).clamp(-1.0, 1.0).acos() })
        });
        m.add_method("FuzzyEq", |_, s, (rhs, epsilon): (AnyUserData, Option<f64>)| {
            let rhs = *rhs.borrow::<Vector3>()?;
            let eps = epsilon.unwrap_or(1e-5) as f32;
            Ok((s.x-rhs.x).abs() <= eps && (s.y-rhs.y).abs() <= eps && (s.z-rhs.z).abs() <= eps)
        });
        m.add_meta_method(MetaMethod::Add, |_, s, rhs: Value| Ok(*s + expect_userdata::<Vector3>(&rhs, "Vector3")?));
        m.add_meta_method(MetaMethod::Sub, |_, s, rhs: Value| Ok(*s - expect_userdata::<Vector3>(&rhs, "Vector3")?));
        m.add_meta_method(MetaMethod::Mul, |_, s, rhs: Value| match rhs {
            Value::Integer(n) => Ok(*s * n as f32),
            Value::Number(n) => Ok(*s * n as f32),
            Value::UserData(d) if d.is::<Vector3>() => Ok(*s * *d.borrow::<Vector3>()?),
            _ => Err(bad_arg("Vector3 multiplication expects a number or Vector3")),
        });
        m.add_meta_method(MetaMethod::Div, |_, s, rhs: Value| match rhs {
            Value::Integer(n) => Ok(*s / n as f32),
            Value::Number(n) => Ok(*s / n as f32),
            Value::UserData(d) if d.is::<Vector3>() => Ok(*s / *d.borrow::<Vector3>()?),
            _ => Err(bad_arg("Vector3 division expects a number or Vector3")),
        });
        m.add_meta_method(MetaMethod::Unm, |_, s, ()| Ok(-*s));
        m.add_meta_method(MetaMethod::Eq, |_, s, rhs: Value| {
            if let Value::UserData(d) = rhs {
                if d.is::<Vector3>() { return Ok(*d.borrow::<Vector3>()? == *s); }
            }
            Ok(false)
        });
        m.add_meta_method(MetaMethod::ToString, |_, s, ()| Ok(format!("Vector3({}, {}, {})", s.x, s.y, s.z)));
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color3 {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl Color3 {
    pub const fn new(r: f32, g: f32, b: f32) -> Self { Self { r, g, b } }
    pub const BLACK: Self = Self::new(0.0, 0.0, 0.0);
    pub const WHITE: Self = Self::new(1.0, 1.0, 1.0);
    pub const RED: Self = Self::new(1.0, 0.0, 0.0);
    pub const GREEN: Self = Self::new(0.0, 1.0, 0.0);
    pub const BLUE: Self = Self::new(0.0, 0.0, 1.0);

    pub fn lerp(self, rhs: Self, a: f32) -> Self {
        Self::new(self.r + (rhs.r-self.r)*a, self.g + (rhs.g-self.g)*a, self.b + (rhs.b-self.b)*a)
    }
    pub fn to_hex(self) -> String {
        let cv = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("#{:02X}{:02X}{:02X}", cv(self.r), cv(self.g), cv(self.b))
    }
    pub fn to_hsv(self) -> (f32, f32, f32) {
        let max = self.r.max(self.g).max(self.b);
        let min = self.r.min(self.g).min(self.b);
        let delta = max - min;
        let h = if delta == 0.0 { 0.0 }
            else if max == self.r { ((self.g - self.b) / delta).rem_euclid(6.0) / 6.0 }
            else if max == self.g { ((self.b - self.r) / delta + 2.0) / 6.0 }
            else { ((self.r - self.g) / delta + 4.0) / 6.0 };
        let s = if max == 0.0 { 0.0 } else { delta / max };
        (h, s, max)
    }
}

impl Add for Color3 { type Output = Self; fn add(self, r: Self) -> Self { Self::new(self.r+r.r, self.g+r.g, self.b+r.b) } }
impl Sub for Color3 { type Output = Self; fn sub(self, r: Self) -> Self { Self::new(self.r-r.r, self.g-r.g, self.b-r.b) } }
impl Mul<f32> for Color3 { type Output = Self; fn mul(self, r: f32) -> Self { Self::new(self.r*r, self.g*r, self.b*r) } }
impl Mul for Color3 { type Output = Self; fn mul(self, r: Self) -> Self { Self::new(self.r*r.r, self.g*r.g, self.b*r.b) } }
impl Div<f32> for Color3 { type Output = Self; fn div(self, r: f32) -> Self { Self::new(self.r/r, self.g/r, self.b/r) } }
impl Neg for Color3 { type Output = Self; fn neg(self) -> Self { Self::new(-self.r, -self.g, -self.b) } }

impl UserData for Color3 {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("R", |_, s| Ok(s.r));
        f.add_field_method_get("G", |_, s| Ok(s.g));
        f.add_field_method_get("B", |_, s| Ok(s.b));
        f.add_field_method_get("r", |_, s| Ok(s.r));
        f.add_field_method_get("g", |_, s| Ok(s.g));
        f.add_field_method_get("b", |_, s| Ok(s.b));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("Lerp", |_, s, (rhs, alpha): (AnyUserData, f64)| Ok(s.lerp(*rhs.borrow::<Color3>()?, alpha as f32)));
        m.add_method("ToHex", |_, s, ()| Ok(s.to_hex()));
        m.add_method("ToHSV", |_, s, ()| Ok(s.to_hsv()));
        m.add_meta_method(MetaMethod::Add, |_, s, rhs: Value| Ok(*s + expect_userdata::<Color3>(&rhs, "Color3")?));
        m.add_meta_method(MetaMethod::Sub, |_, s, rhs: Value| Ok(*s - expect_userdata::<Color3>(&rhs, "Color3")?));
        m.add_meta_method(MetaMethod::Mul, |_, s, rhs: Value| match rhs {
            Value::Integer(n) => Ok(*s * n as f32),
            Value::Number(n) => Ok(*s * n as f32),
            Value::UserData(d) if d.is::<Color3>() => Ok(*s * *d.borrow::<Color3>()?),
            _ => Err(bad_arg("Color3 multiplication expects a number or Color3")),
        });
        m.add_meta_method(MetaMethod::Div, |_, s, rhs: Value| match rhs {
            Value::Integer(n) => Ok(*s / n as f32),
            Value::Number(n) => Ok(*s / n as f32),
            _ => Err(bad_arg("Color3 division expects a number")),
        });
        m.add_meta_method(MetaMethod::Unm, |_, s, ()| Ok(-*s));
        m.add_meta_method(MetaMethod::Eq, |_, s, rhs: Value| {
            if let Value::UserData(d) = rhs {
                if d.is::<Color3>() { return Ok(*d.borrow::<Color3>()? == *s); }
            }
            Ok(false)
        });
        m.add_meta_method(MetaMethod::ToString, |_, s, ()| Ok(format!("Color3({}, {}, {})", s.r, s.g, s.b)));
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CFrame {
    pub position: Vector3,
    pub rotation: Quat,
}

impl Default for CFrame { fn default() -> Self { Self::IDENTITY } }

impl CFrame {
    pub const IDENTITY: Self = Self { position: Vector3::ZERO, rotation: Quat::IDENTITY };

    pub fn new(position: Vector3, rotation: Quat) -> Self { Self { position, rotation: rotation.normalize() } }
    pub fn from_position(x: f32, y: f32, z: f32) -> Self { Self::new(Vector3::new(x, y, z), Quat::IDENTITY) }
    pub fn angles(rx: f32, ry: f32, rz: f32) -> Self {
        Self::new(Vector3::ZERO, Quat::from_euler(EulerRot::XYZ, rx, ry, rz))
    }
    pub fn look_at(position: Vector3, target: Vector3, up: Vector3) -> Self {
        let forward = (target.as_glam() - position.as_glam()).normalize_or_zero();
        if forward.length_squared() == 0.0 { return Self::from_position(position.x, position.y, position.z); }
        let mut right = forward.cross(up.as_glam()).normalize_or_zero();
        if right.length_squared() == 0.0 {
            let fallback = if forward.y.abs() < 0.99 { GVec3::Y } else { GVec3::X };
            right = forward.cross(fallback).normalize_or_zero();
        }
        let actual_up = right.cross(forward).normalize_or_zero();
        let basis = Mat3::from_cols(right, actual_up, -forward);
        Self::new(position, Quat::from_mat3(&basis))
    }
    pub fn right_vector(self) -> Vector3 { Vector3::from_glam(self.rotation * GVec3::X) }
    pub fn up_vector(self) -> Vector3 { Vector3::from_glam(self.rotation * GVec3::Y) }
    pub fn look_vector(self) -> Vector3 { Vector3::from_glam(self.rotation * GVec3::NEG_Z) }
    pub fn point_to_world_space(self, p: Vector3) -> Vector3 {
        self.position + Vector3::from_glam(self.rotation * p.as_glam())
    }
    pub fn point_to_object_space(self, p: Vector3) -> Vector3 {
        Vector3::from_glam(self.rotation.inverse() * (p - self.position).as_glam())
    }
    pub fn vector_to_world_space(self, v: Vector3) -> Vector3 { Vector3::from_glam(self.rotation * v.as_glam()) }
    pub fn vector_to_object_space(self, v: Vector3) -> Vector3 { Vector3::from_glam(self.rotation.inverse() * v.as_glam()) }
    pub fn inverse(self) -> Self {
        let inv_rot = self.rotation.inverse();
        let inv_pos = inv_rot * -self.position.as_glam();
        Self::new(Vector3::from_glam(inv_pos), inv_rot)
    }
    pub fn lerp(self, rhs: Self, alpha: f32) -> Self {
        Self::new(self.position.lerp(rhs.position, alpha), self.rotation.slerp(rhs.rotation, alpha))
    }
    pub fn components(self) -> [f32; 12] {
        let m = Mat3::from_quat(self.rotation);
        [
            self.position.x, self.position.y, self.position.z,
            m.x_axis.x, m.y_axis.x, m.z_axis.x,
            m.x_axis.y, m.y_axis.y, m.z_axis.y,
            m.x_axis.z, m.y_axis.z, m.z_axis.z,
        ]
    }
    pub fn from_components(values: &[f32]) -> Self {
        let p = Vector3::new(values[0], values[1], values[2]);
        let matrix = Mat3::from_cols(
            GVec3::new(values[3], values[6], values[9]),
            GVec3::new(values[4], values[7], values[10]),
            GVec3::new(values[5], values[8], values[11]),
        );
        Self::new(p, Quat::from_mat3(&matrix))
    }
}

impl Mul for CFrame {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self::new(
            self.position + Vector3::from_glam(self.rotation * rhs.position.as_glam()),
            self.rotation * rhs.rotation,
        )
    }
}

impl UserData for CFrame {
    fn add_fields<F: UserDataFields<Self>>(f: &mut F) {
        f.add_field_method_get("Position", |_, s| Ok(s.position));
        f.add_field_method_get("p", |_, s| Ok(s.position));
        f.add_field_method_get("X", |_, s| Ok(s.position.x));
        f.add_field_method_get("Y", |_, s| Ok(s.position.y));
        f.add_field_method_get("Z", |_, s| Ok(s.position.z));
        f.add_field_method_get("RightVector", |_, s| Ok(s.right_vector()));
        f.add_field_method_get("UpVector", |_, s| Ok(s.up_vector()));
        f.add_field_method_get("LookVector", |_, s| Ok(s.look_vector()));
        f.add_field_method_get("Rotation", |_, s| Ok(Self::new(Vector3::ZERO, s.rotation)));
    }
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("Inverse", |_, s, ()| Ok(s.inverse()));
        m.add_method("ToWorldSpace", |_, s, rhs: AnyUserData| Ok(*s * *rhs.borrow::<CFrame>()?));
        m.add_method("ToObjectSpace", |_, s, rhs: AnyUserData| Ok(s.inverse() * *rhs.borrow::<CFrame>()?));
        m.add_method("PointToWorldSpace", |_, s, p: AnyUserData| Ok(s.point_to_world_space(*p.borrow::<Vector3>()?)));
        m.add_method("PointToObjectSpace", |_, s, p: AnyUserData| Ok(s.point_to_object_space(*p.borrow::<Vector3>()?)));
        m.add_method("VectorToWorldSpace", |_, s, p: AnyUserData| Ok(s.vector_to_world_space(*p.borrow::<Vector3>()?)));
        m.add_method("VectorToObjectSpace", |_, s, p: AnyUserData| Ok(s.vector_to_object_space(*p.borrow::<Vector3>()?)));
        m.add_method("Lerp", |_, s, (rhs, alpha): (AnyUserData, f64)| Ok(s.lerp(*rhs.borrow::<CFrame>()?, alpha as f32)));
        m.add_method("GetComponents", |_, s, ()| {
            let c = s.components();
            Ok((c[0] as f64, c[1] as f64, c[2] as f64,
                c[3] as f64, c[4] as f64, c[5] as f64,
                c[6] as f64, c[7] as f64, c[8] as f64,
                c[9] as f64, c[10] as f64, c[11] as f64))
        });
        // CFrame * CFrame returns a CFrame, while CFrame * Vector3 returns a
        // Vector3. Return Value explicitly so the Rust match arms have one type.
        m.add_meta_method(MetaMethod::Mul, |lua, s, rhs: Value| match rhs {
            Value::UserData(d) if d.is::<CFrame>() => {
                let rhs = *d.borrow::<CFrame>()?;
                Ok(Value::UserData(lua.create_userdata(*s * rhs)?))
            }
            Value::UserData(d) if d.is::<Vector3>() => {
                let rhs = *d.borrow::<Vector3>()?;
                Ok(Value::UserData(lua.create_userdata(s.point_to_world_space(rhs))?))
            }
            _ => Err(bad_arg("CFrame multiplication expects CFrame or Vector3")),
        });
        m.add_meta_method(MetaMethod::Add, |_, s, rhs: Value| {
            let v = expect_userdata::<Vector3>(&rhs, "Vector3")?;
            Ok(Self::new(s.position + v, s.rotation))
        });
        m.add_meta_method(MetaMethod::Sub, |_, s, rhs: Value| {
            let v = expect_userdata::<Vector3>(&rhs, "Vector3")?;
            Ok(Self::new(s.position - v, s.rotation))
        });
        m.add_meta_method(MetaMethod::Eq, |_, s, rhs: Value| {
            if let Value::UserData(d) = rhs {
                if d.is::<CFrame>() { return Ok(*d.borrow::<CFrame>()? == *s); }
            }
            Ok(false)
        });
        m.add_meta_method(MetaMethod::ToString, |_, s, ()| {
            Ok(format!("CFrame({}, {}, {})", s.position.x, s.position.y, s.position.z))
        });
    }
}

pub fn register_math_types(lua: &Lua) -> Result<()> {
    let globals = lua.globals();

    let v2 = lua.create_table()?;
    v2.set("new", lua.create_function(|_, (x, y): (f64, f64)| Ok(Vector2::new(x as f32, y as f32)))?)?;
    v2.set("zero", lua.create_userdata(Vector2::ZERO)?)?;
    v2.set("one", lua.create_userdata(Vector2::ONE)?)?;
    v2.set("xAxis", lua.create_userdata(Vector2::X_AXIS)?)?;
    v2.set("yAxis", lua.create_userdata(Vector2::Y_AXIS)?)?;
    globals.set("Vector2", v2)?;

    let v3 = lua.create_table()?;
    v3.set("new", lua.create_function(|_, (x, y, z): (f64, f64, f64)| Ok(Vector3::new(x as f32, y as f32, z as f32)))?)?;
    v3.set("zero", lua.create_userdata(Vector3::ZERO)?)?;
    v3.set("one", lua.create_userdata(Vector3::ONE)?)?;
    v3.set("xAxis", lua.create_userdata(Vector3::X_AXIS)?)?;
    v3.set("yAxis", lua.create_userdata(Vector3::Y_AXIS)?)?;
    v3.set("zAxis", lua.create_userdata(Vector3::Z_AXIS)?)?;
    globals.set("Vector3", v3)?;

    let color = lua.create_table()?;
    color.set("new", lua.create_function(|_, (r, g, b): (f64, f64, f64)| Ok(Color3::new(r as f32, g as f32, b as f32)))?)?;
    color.set("fromRGB", lua.create_function(|_, (r, g, b): (f64, f64, f64)| {
        Ok(Color3::new((r / 255.0) as f32, (g / 255.0) as f32, (b / 255.0) as f32))
    })?)?;
    color.set("black", lua.create_userdata(Color3::BLACK)?)?;
    color.set("white", lua.create_userdata(Color3::WHITE)?)?;
    color.set("red", lua.create_userdata(Color3::RED)?)?;
    color.set("green", lua.create_userdata(Color3::GREEN)?)?;
    color.set("blue", lua.create_userdata(Color3::BLUE)?)?;
    globals.set("Color3", color)?;

    let cf = lua.create_table()?;
    cf.set("new", lua.create_function(|_, args: Variadic<Value>| {
        match args.len() {
            0 => Ok(CFrame::IDENTITY),
            1 => match &args[0] {
                Value::UserData(d) if d.is::<Vector3>() => {
                    let p = *d.borrow::<Vector3>()?;
                    Ok(CFrame::from_position(p.x, p.y, p.z))
                }
                _ => Err(bad_arg("CFrame.new expects no args, a Vector3, 3 numbers, or 12 components")),
            },
            3 => {
                let x = number(&args[0])?; let y = number(&args[1])?; let z = number(&args[2])?;
                Ok(CFrame::from_position(x, y, z))
            }
            12 => {
                let values = args.iter().map(number).collect::<Result<Vec<_>>>()?;
                Ok(CFrame::from_components(&values))
            }
            _ => Err(bad_arg("CFrame.new expects no args, a Vector3, 3 numbers, or 12 components")),
        }
    })?)?;
    cf.set("Angles", lua.create_function(|_, (x, y, z): (f64, f64, f64)| Ok(CFrame::angles(x as f32, y as f32, z as f32)))?)?;
    cf.set("fromEulerAnglesXYZ", lua.create_function(|_, (x, y, z): (f64, f64, f64)| Ok(CFrame::angles(x as f32, y as f32, z as f32)))?)?;
    cf.set("lookAt", lua.create_function(|_, (position, target, up): (AnyUserData, AnyUserData, Option<AnyUserData>)| {
        let p = *position.borrow::<Vector3>()?;
        let t = *target.borrow::<Vector3>()?;
        let u = match up { Some(value) => *value.borrow::<Vector3>()?, None => Vector3::Y_AXIS };
        Ok(CFrame::look_at(p, t, u))
    })?)?;
    cf.set("identity", lua.create_userdata(CFrame::IDENTITY)?)?;
    globals.set("CFrame", cf)?;

    Ok(())
}
