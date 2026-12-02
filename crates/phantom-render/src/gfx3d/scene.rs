//! Scene graph (`Scene`, `Object3D`, `Group`, `Mesh`, `InstancedMesh`, `Points`),
//! lights, fog and the perspective camera.

use super::geometry::Geometry;
use super::material::{Color, Material};
use super::math::{vec3, Euler, EulerOrder, Mat4, Quat, Vec3};
use std::ops::{Index, IndexMut};
use std::sync::Arc;

/// Handle to a node in a [`Scene`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeId(pub usize);

/// Handle to a material in a [`Scene`] (materials are shared like in three.js).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MatId(pub usize);

/// `light.shadow` for a directional light (orthographic shadow camera).
#[derive(Clone, Debug, PartialEq)]
pub struct Shadow {
    /// `shadow.mapSize` (square)
    pub map_size: u32,
    pub bias: f32,
    pub normal_bias: f32,
    /// `shadow.radius` (PCF blur, texels)
    pub radius: f32,
    /// `shadow.camera.left/right/top/bottom/near/far`
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
    pub near: f32,
    pub far: f32,
}

impl Default for Shadow {
    fn default() -> Self {
        Shadow { map_size: 512, bias: 0.0, normal_bias: 0.0, radius: 1.0, left: -5.0, right: 5.0, top: 5.0, bottom: -5.0, near: 0.5, far: 500.0 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Light {
    /// `new AmbientLight(color, intensity = 1)`
    Ambient { color: Color, intensity: f32 },
    /// `new HemisphereLight(skyColor, groundColor, intensity = 1)`; "up" is the node position (default +Y).
    Hemisphere { sky: Color, ground: Color, intensity: f32 },
    /// `new DirectionalLight(color, intensity = 1)`; shines from the node's world position towards `target`.
    Directional { color: Color, intensity: f32, target: Vec3, shadow: Shadow },
    /// `new PointLight(color, intensity = 1, distance = 0, decay = 2)`
    Point { color: Color, intensity: f32, distance: f32, decay: f32 },
}

#[derive(Clone, Debug)]
pub enum NodeKind {
    /// `Group` / plain `Object3D`
    Group,
    /// `Mesh` (`instances: Some(..)` = `InstancedMesh`, one local matrix per instance).
    Mesh { geometry: Arc<Geometry>, material: MatId, instances: Option<Vec<Mat4>> },
    /// `Points` with a `PointsMaterial`. Size is in output pixels (`sizeAttenuation: false`)
    /// or world units at distance 1 when `size_attenuation` (three's formula with the render height).
    Points { positions: Vec<Vec3>, color: Color, size: f32, size_attenuation: bool, opacity: f32, fog: bool },
    Light(Light),
}

/// `Object3D`
#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    pub position: Vec3,
    pub rotation: Euler,
    pub scale: Vec3,
    pub visible: bool,
    pub cast_shadow: bool,
    pub receive_shadow: bool,
    /// `renderOrder` (only affects transparent sorting here: lower first).
    pub render_order: i32,
    pub kind: NodeKind,
    pub children: Vec<NodeId>,
    pub parent: Option<NodeId>,
}

impl Node {
    pub fn new(kind: NodeKind) -> Node {
        Node {
            name: String::new(),
            position: Vec3::ZERO,
            rotation: Euler::default(),
            scale: Vec3::ONE,
            visible: true,
            cast_shadow: false,
            receive_shadow: false,
            render_order: 0,
            kind,
            children: Vec::new(),
            parent: None,
        }
    }
    /// `object.matrix` (local) = T * R * S
    pub fn local_matrix(&self) -> Mat4 {
        Mat4::compose(self.position, Quat::from_euler(self.rotation), self.scale)
    }
    /// `obj.quaternion` (derived from the Euler rotation).
    pub fn quaternion(&self) -> Quat {
        Quat::from_euler(self.rotation)
    }
    /// `obj.quaternion.copy(q)` (writes back into the Euler, keeping the order).
    pub fn set_quaternion(&mut self, q: Quat) {
        self.rotation = Euler::from_quat(q, self.rotation.order);
    }
    /// `obj.rotateX(a)` etc. (local-axis rotation)
    pub fn rotate_on_axis(&mut self, axis: Vec3, angle: f32) {
        let q = self.quaternion() * Quat::from_axis_angle(axis, angle);
        self.set_quaternion(q);
    }
    /// `instancedMesh.setMatrixAt(i, m)`
    pub fn set_matrix_at(&mut self, i: usize, m: Mat4) {
        if let NodeKind::Mesh { instances: Some(v), .. } = &mut self.kind {
            if i < v.len() {
                v[i] = m;
            }
        }
    }
    /// The material handle of a mesh.
    pub fn material(&self) -> Option<MatId> {
        match self.kind {
            NodeKind::Mesh { material, .. } => Some(material),
            _ => None,
        }
    }
    pub fn light_mut(&mut self) -> Option<&mut Light> {
        match &mut self.kind {
            NodeKind::Light(l) => Some(l),
            _ => None,
        }
    }
}

/// `scene.fog`
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fog {
    /// `new Fog(color, near = 1, far = 1000)`
    Linear { color: Color, near: f32, far: f32 },
    /// `new FogExp2(color, density = 0.00025)`
    Exp2 { color: Color, density: f32 },
}

/// `scene.environment` stand-in: a uniform grey environment (the app used
/// `PMREMGenerator.fromScene(new RoomEnvironment())`). Adds `radiance * intensity`
/// diffuse and a roughness-dependent specular term to Standard materials only.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Environment {
    pub radiance: Color,
    /// `scene.environmentIntensity`
    pub intensity: f32,
}

impl Environment {
    /// Approximation of `RoomEnvironment` (a bright neutral room).
    pub fn room(intensity: f32) -> Environment {
        Environment { radiance: Color::linear(0.75, 0.75, 0.75), intensity }
    }
}

/// `Scene`: an arena of nodes (root = `scene.root()`), shared materials, fog, background.
#[derive(Clone, Debug)]
pub struct Scene {
    nodes: Vec<Node>,
    materials: Vec<Material>,
    /// `scene.background` (solid colour; `None` = renderer clear colour)
    pub background: Option<Color>,
    pub fog: Option<Fog>,
    pub environment: Option<Environment>,
}

impl Default for Scene {
    fn default() -> Self {
        Scene::new()
    }
}

impl Scene {
    pub fn new() -> Scene {
        Scene { nodes: vec![Node::new(NodeKind::Group)], materials: Vec::new(), background: None, fog: None, environment: None }
    }
    pub fn root(&self) -> NodeId {
        NodeId(0)
    }
    pub fn nodes_len(&self) -> usize {
        self.nodes.len()
    }

    /// `parent.add(node)`; returns the new node's handle.
    pub fn add(&mut self, parent: NodeId, mut node: Node) -> NodeId {
        let id = NodeId(self.nodes.len());
        node.parent = Some(parent);
        self.nodes.push(node);
        self.nodes[parent.0].children.push(id);
        id
    }
    /// `const g = new Group(); parent.add(g)`
    pub fn group(&mut self, parent: NodeId) -> NodeId {
        self.add(parent, Node::new(NodeKind::Group))
    }
    /// `parent.add(new Mesh(geometry, material))`
    pub fn mesh(&mut self, parent: NodeId, geometry: Arc<Geometry>, material: MatId) -> NodeId {
        self.add(parent, Node::new(NodeKind::Mesh { geometry, material, instances: None }))
    }
    /// `parent.add(new InstancedMesh(geometry, material, count))` (all identity matrices).
    pub fn instanced_mesh(&mut self, parent: NodeId, geometry: Arc<Geometry>, material: MatId, count: usize) -> NodeId {
        self.add(parent, Node::new(NodeKind::Mesh { geometry, material, instances: Some(vec![Mat4::IDENTITY; count]) }))
    }
    /// `parent.add(light)`
    pub fn light(&mut self, parent: NodeId, light: Light) -> NodeId {
        let mut n = Node::new(NodeKind::Light(light));
        if let NodeKind::Light(Light::Hemisphere { .. }) = n.kind {
            n.position = Vec3::Y; // three: HemisphereLight.position = Object3D.DEFAULT_UP
        }
        self.add(parent, n)
    }
    /// `parent.add(new Points(geometry, new PointsMaterial({ color, size, sizeAttenuation })))`
    pub fn points(&mut self, parent: NodeId, positions: Vec<Vec3>, color: Color, size: f32, size_attenuation: bool) -> NodeId {
        self.add(parent, Node::new(NodeKind::Points { positions, color, size, size_attenuation, opacity: 1.0, fog: true }))
    }
    /// `parent.remove(child)` (the node stays allocated but is no longer drawn).
    pub fn remove(&mut self, child: NodeId) {
        if let Some(p) = self.nodes[child.0].parent.take() {
            self.nodes[p.0].children.retain(|c| *c != child);
        }
    }
    /// `newParent.attach`-free reparent: `newParent.add(child)` (local transform kept).
    pub fn reparent(&mut self, child: NodeId, new_parent: NodeId) {
        self.remove(child);
        self.nodes[child.0].parent = Some(new_parent);
        self.nodes[new_parent.0].children.push(child);
    }

    /// Register a material; share the handle between meshes like a shared three material.
    pub fn material(&mut self, m: Material) -> MatId {
        self.materials.push(m);
        MatId(self.materials.len() - 1)
    }
    pub fn mat(&self, id: MatId) -> &Material {
        &self.materials[id.0]
    }
    pub fn mat_mut(&mut self, id: MatId) -> &mut Material {
        &mut self.materials[id.0]
    }

    /// `object.matrixWorld`
    pub fn world_matrix(&self, id: NodeId) -> Mat4 {
        let n = &self.nodes[id.0];
        let local = n.local_matrix();
        match n.parent {
            Some(p) => self.world_matrix(p) * local,
            None => local,
        }
    }
    /// `object.getWorldPosition(v)`
    pub fn world_position(&self, id: NodeId) -> Vec3 {
        self.world_matrix(id).get_position()
    }
    /// `object.lookAt(x, y, z)` for meshes/groups: rotates so local +Z faces `target` (world space).
    /// (Cameras and lights face with -Z; use [`PerspectiveCamera::look_at`] for cameras.)
    pub fn look_at(&mut self, id: NodeId, target: Vec3) {
        let wpos = self.world_position(id);
        let is_light = matches!(self.nodes[id.0].kind, NodeKind::Light(_));
        let m = if is_light { Mat4::look_at(wpos, target, Vec3::Y) } else { Mat4::look_at(target, wpos, Vec3::Y) };
        let mut q = Quat::from_rotation_matrix(&m);
        if let Some(p) = self.nodes[id.0].parent {
            let (_, pq, _) = self.world_matrix(p).decompose();
            q = pq.conjugate() * q;
        }
        self.nodes[id.0].set_quaternion(q);
    }
    /// Visit every node reachable from the root with its world matrix (visibility-culled).
    pub(crate) fn walk<'s>(&'s self, mut f: impl FnMut(NodeId, &'s Node, &Mat4)) {
        let mut stack = vec![(NodeId(0), Mat4::IDENTITY)];
        while let Some((id, parent_m)) = stack.pop() {
            let n = &self.nodes[id.0];
            if !n.visible {
                continue;
            }
            let m = parent_m * n.local_matrix();
            f(id, n, &m);
            for c in n.children.iter().rev() {
                stack.push((*c, m));
            }
        }
    }
}

impl Index<NodeId> for Scene {
    type Output = Node;
    fn index(&self, id: NodeId) -> &Node {
        &self.nodes[id.0]
    }
}
impl IndexMut<NodeId> for Scene {
    fn index_mut(&mut self, id: NodeId) -> &mut Node {
        &mut self.nodes[id.0]
    }
}

/// `new PerspectiveCamera(fov = 50, aspect = 1, near = 0.1, far = 2000)` (fov = vertical, degrees).
#[derive(Clone, Debug, PartialEq)]
pub struct PerspectiveCamera {
    pub fov: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,
    pub zoom: f32,
    pub position: Vec3,
    pub rotation: Euler,
    pub up: Vec3,
}

impl PerspectiveCamera {
    pub fn new(fov: f32, aspect: f32, near: f32, far: f32) -> PerspectiveCamera {
        PerspectiveCamera { fov, aspect, near, far, zoom: 1.0, position: Vec3::ZERO, rotation: Euler::default(), up: Vec3::Y }
    }
    /// `camera.lookAt(x, y, z)`
    pub fn look_at(&mut self, target: Vec3) {
        let m = Mat4::look_at(self.position, target, self.up);
        self.rotation = Euler::from_rotation_matrix(&m, self.rotation.order);
    }
    /// `camera.matrixWorld`
    pub fn world_matrix(&self) -> Mat4 {
        Mat4::compose(self.position, Quat::from_euler(self.rotation), Vec3::ONE)
    }
    /// `camera.matrixWorldInverse`
    pub fn view_matrix(&self) -> Mat4 {
        self.world_matrix().inverse()
    }
    /// `camera.projectionMatrix`
    pub fn projection_matrix(&self) -> Mat4 {
        let top = self.near * (self.fov.to_radians() * 0.5).tan() / self.zoom;
        let height = 2.0 * top;
        let width = self.aspect * height;
        let left = -0.5 * width;
        Mat4::frustum(left, left + width, top, top - height, self.near, self.far)
    }
    /// `v.project(camera)` -> NDC (x, y in -1..1, z in -1..1).
    pub fn project(&self, p: Vec3) -> Vec3 {
        (self.projection_matrix() * self.view_matrix()).transform_point(p)
    }
    /// Unit forward vector (camera -Z in world space).
    pub fn forward(&self) -> Vec3 {
        Quat::from_euler(self.rotation).rotate(vec3(0.0, 0.0, -1.0))
    }
    /// Set the Euler order (e.g. `camera.rotation.order = "YXZ"`).
    pub fn with_order(mut self, order: EulerOrder) -> Self {
        self.rotation.order = order;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hierarchy_transforms() {
        let mut s = Scene::new();
        let g = s.group(s.root());
        s[g].position = vec3(1.0, 0.0, 0.0);
        s[g].rotation.y = std::f32::consts::FRAC_PI_2;
        s[g].scale = Vec3::splat(2.0);
        let c = s.group(g);
        s[c].position = vec3(1.0, 0.0, 0.0);
        let p = s.world_position(c);
        // child at local +X, parent rotated 90deg about Y (+X -> -Z), scaled 2, then moved +1 X
        assert!((p - vec3(1.0, 0.0, -2.0)).length() < 1e-5, "{p:?}");
    }

    #[test]
    fn object_look_at_points_plus_z() {
        let mut s = Scene::new();
        let o = s.group(s.root());
        s[o].position = vec3(0.0, 0.0, 0.0);
        s.look_at(o, vec3(10.0, 0.0, 0.0));
        let z = s.world_matrix(o).transform_dir(Vec3::Z);
        assert!((z - Vec3::X).length() < 1e-3, "{z:?}");
    }

    #[test]
    fn camera_projection_center() {
        let mut cam = PerspectiveCamera::new(60.0, 9.0 / 16.0, 0.1, 100.0);
        cam.position = vec3(3.0, 4.0, 5.0);
        cam.look_at(vec3(0.0, 1.0, 0.0));
        let ndc = cam.project(vec3(0.0, 1.0, 0.0));
        assert!(ndc.x.abs() < 1e-4 && ndc.y.abs() < 1e-4 && ndc.z > -1.0 && ndc.z < 1.0);
        // A point above the target projects above the centre.
        assert!(cam.project(vec3(0.0, 2.0, 0.0)).y > 0.0);
    }
}
