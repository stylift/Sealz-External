// RAYCAST FOR WALLCHECK (PURE VIBECODE BY CHATGPT). im lazy

use glam::Vec3;
use crate::core::roblox::CFrame;

const EPSILON: f32 = 3.0e-6;

#[derive(Clone, Copy, Debug)]
pub struct RaycastObject {
    pub cframe: CFrame,
    pub size: Vec3,
}

#[derive(Clone, Copy, Debug)]
pub struct RaycastHit {
    pub position: Vec3,
    pub normal: Vec3,
    pub distance: f32,
    pub object_index: usize,
    pub cframe: CFrame,
    pub size: Vec3,
}

#[derive(Default, Debug)]
pub struct Raycast {
    objects: Vec<RaycastObject>,
}

impl Raycast {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_objects(objects: Vec<(CFrame, Vec3)>) -> Self {
        Self {
            objects: objects
                .into_iter()
                .map(|(cframe, size)| RaycastObject { cframe, size })
                .collect(),
        }
    }

    pub fn add(&mut self, cframe: CFrame, size: Vec3) {
        self.objects.push(RaycastObject { cframe, size });
    }

    pub fn clear(&mut self) {
        self.objects.clear();
    }

    pub fn len(&self) -> usize {
        self.objects.len()
    }

    pub fn is_empty(&self) -> bool {
        self.objects.is_empty()
    }
    pub fn get(&self) -> &Vec<RaycastObject> {
        &self.objects
    }

    pub fn ray(&self, start: Vec3, target: Vec3) -> bool {
        let direction = target - start;
        let ray_length = direction.length();

        if !ray_length.is_finite() || ray_length <= EPSILON {
            return false;
        }

        let mut closest: Option<RaycastHit> = None;

        let max_incs = 285.0;

        for (index, object) in self.objects.iter().enumerate() {
            let close1 = (object.cframe.position() - start).length();
            let close2 = (object.cframe.position() - target).length();

            if close1 > max_incs && close2 > max_incs {
                continue;
            };

            let Some((t, normal)) =
                Self::intersect_box(start, direction, object.cframe, object.size)
            else {
                continue;
            };

            let distance = t * ray_length;

            if closest
                .as_ref()
                .is_some_and(|hit| distance >= hit.distance)
            {
                continue;
            }

            let position = start + direction * t;

            closest = Some(RaycastHit {
                position,
                normal,
                distance,
                object_index: index,
                cframe: object.cframe,
                size: object.size,
            });
        }

        !closest.is_none()
    }

    fn intersect_box(
        start: Vec3,
        direction: Vec3,
        cframe: CFrame,
        size: Vec3,
    ) -> Option<(f32, Vec3)> {
        if !size.is_finite() || size.cmplt(Vec3::ZERO).any() {
            return None;
        }

        let local_start = cframe.point_to_object_space(start);
        let local_direction = cframe.vector_to_object_space(direction);
        let half_size = size / 2.0;

        let origins = local_start.to_array();
        let directions = local_direction.to_array();
        let extents = half_size.to_array();

        let axes = [Vec3::X, Vec3::Y, Vec3::Z];

        let mut t_enter = f32::NEG_INFINITY;
        let mut t_exit = f32::INFINITY;

        let mut enter_normal = Vec3::ZERO;
        let mut exit_normal = Vec3::ZERO;

        for axis in 0..3 {
            let origin = origins[axis];
            let dir = directions[axis];
            let extent = extents[axis];

            if dir.abs() <= EPSILON {
                if origin < -extent || origin > extent {
                    return None;
                }

                continue;
            }

            let mut t1 = (-extent - origin) / dir;
            let mut t2 = (extent - origin) / dir;

            let mut n1 = -axes[axis];
            let mut n2 = axes[axis];

            if t1 > t2 {
                core::mem::swap(&mut t1, &mut t2);
                core::mem::swap(&mut n1, &mut n2);
            }

            if t1 > t_enter {
                t_enter = t1;
                enter_normal = n1;
            }

            if t2 < t_exit {
                t_exit = t2;
                exit_normal = n2;
            }

            if t_enter > t_exit {
                return None;
            }
        }

        if t_exit < 0.0 || t_enter > 1.0 {
            return None;
        }

        let (t, local_normal) = if t_enter >= 0.0 {
            (t_enter, enter_normal)
        } else {
            (t_exit, exit_normal)
        };

        if !(0.0..=1.0).contains(&t) {
            return None;
        }

        let normal = cframe
            .vector_to_world_space(local_normal)
            .normalize_or_zero();

        Some((t, normal))
    }
}