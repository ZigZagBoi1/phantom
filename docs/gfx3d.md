# gfx3d: software 3D renderer (three.js stand-in)

`phantom_render::gfx3d` is a small CPU renderer for porting the old app's three.js r170 scenes
(blox, space, cutaway, diorama, ps2, and story art modes "3d"/"ps2") frame by frame, offline.
It writes a premultiplied `tiny_skia::Pixmap` that you draw onto the 2D canvas with
`Canvas::draw_image(&pix, x, y, w, h)`.

- Source: `crates/phantom-render/src/gfx3d.rs` plus `src/gfx3d/{math,geometry,material,scene,raster}.rs`
- Demo: `cargo run --release -p phantom-render --example gfx3d_demo` writes `target/gfx3d_demo.png`.
  On this machine a 1080×1920 frame with 2×2 supersampling, a 2048² PCF shadow map, fog and about 6k triangles takes about 100 ms.

## Conventions (same as three.js)
- Right-handed, +Y up, the camera looks down −Z. Angles are in radians, except `PerspectiveCamera.fov`, which is vertical and in degrees.
- `Euler` defaults to order `XYZ` (matrix = Rx·Ry·Rz). Every order is supported.
- `Mat4` is column-major, with `m[col*4+row]`, the same layout as `Matrix4.elements`. `a * b` is `a.multiply(b)`.
- `Color` is stored in **linear** space. `Color::hex(0xRRGGBB)`, `Color::css("#abc")` and `Color::from(0x..)` convert from sRGB, just like `new THREE.Color(...)`.
  `Color::lerp` works in linear space, as three.js does.
- Front faces wind counter-clockwise. Geometry builders reproduce three's vertex order, UVs, normals and default parameters.
- Rendering order also follows three. Lighting is computed in linear space, then `toneMapping` is applied, then the output is sRGB-encoded,
  then **fog is mixed in output space**, and blending also happens in output space. Clear colours and `scene.background` are not tone-mapped.

## API overview

```rust
use phantom_render::gfx3d::*;
use std::sync::Arc;

let mut scene = Scene::new();
let root = scene.root();
scene.fog = Some(Fog::Linear { color: Color::hex(0xBFD4E6), near: 12.0, far: 40.0 });

let mat = scene.material(Material::standard("#c0504d").roughness(0.6).flat());   // MatId (shared)
let g = scene.group(root);                                                          // NodeId
let m = scene.mesh(g, Arc::new(Geometry::cube(1.0, 1.0, 1.0)), mat);
scene[m].position.set(0.0, 0.5, 0.0);
scene[m].rotation.y = 0.3;
scene[m].cast_shadow = true;

let sun = scene.light(root, Light::Directional {
    color: Color::css("#FFF1DC"), intensity: 1.6, target: Vec3::ZERO,
    shadow: Shadow { map_size: 1024, bias: -0.0015, ..Default::default() },
});
scene[sun].position.set(5.0, 10.0, 4.0);
scene[sun].cast_shadow = true;
scene.light(root, Light::Hemisphere { sky: Color::css("#DDE6F0"), ground: Color::css("#6B5B4A"), intensity: 0.9 });

let mut cam = PerspectiveCamera::new(30.0, 9.0 / 16.0, 0.05, 80.0);
cam.position = vec3(6.0, 5.0, 9.0);
cam.look_at(vec3(0.0, 1.0, 0.0));

let mut r = Renderer::new(1080, 1920);
r.set_clear_color(Color::hex(0xBFD4E6), 1.0);
r.shadows = true;
r.shadow_type = ShadowType::PcfSoft;
r.tone_mapping = ToneMapping::AcesFilmic;
r.tone_mapping_exposure = 1.05;
let pix = r.render(&scene, &cam);         // or r.render_into(&scene, &cam, &mut pixmap)
canvas.draw_image(&pix, 0.0, 0.0, 1080.0, 1920.0);
```

The scene is an arena. `scene.add/group/mesh/light/points/instanced_mesh(parent, ...)` returns a `NodeId`.
Index the scene with that id to mutate a node, for example `scene[id].position`, `.rotation`, `.scale`, `.visible`, `.cast_shadow`, `.receive_shadow` and `.render_order`.
Materials live in the scene, so several meshes can share one, as in three. Change a shared material with `scene.mat_mut(id)`, for example `scene.mat_mut(win).emissive_intensity = 1.2`.
The arena keeps porting simple: build the scene once in `setup`, keep the ids, and mutate them in each frame's update, which is the same pattern as the JS.

## three.js → gfx3d mapping

| three.js | gfx3d |
|---|---|
| `new THREE.Scene()` | `Scene::new()`; the root is `scene.root()` |
| `scene.add(obj)` / `parent.add(obj)` | `scene.mesh(parent, geo, mat)`, `scene.group(parent)`, `scene.light(parent, l)`, `scene.add(parent, Node::new(kind))` |
| `parent.remove(obj)` | `scene.remove(id)` |
| `new Group()` / `new Object3D()` | `scene.group(parent)` |
| `new Mesh(geo, mat)` | `scene.mesh(parent, Arc::new(geo), scene.material(mat))` |
| `new InstancedMesh(geo, mat, n)` | `scene.instanced_mesh(parent, geo, mat, n)` |
| `inst.setMatrixAt(i, m)` | `scene[id].set_matrix_at(i, m)` |
| `m.compose(p, q, s)` | `Mat4::compose(p, q, s)` |
| `obj.position.set(x,y,z)` / `.x = ` | `scene[id].position.set(x,y,z)` / `.position.x = ` |
| `obj.rotation.set(x,y,z)`, `.rotation.y =` | `scene[id].rotation.set(x,y,z)`, `.rotation.y =` |
| `obj.rotation.order = "YXZ"` | `scene[id].rotation.order = EulerOrder::YXZ` |
| `obj.scale.setScalar(s)` | `scene[id].scale = Vec3::splat(s)` |
| `obj.quaternion.copy(q)` | `scene[id].set_quaternion(q)` |
| `obj.rotateX(a)` / `rotateOnAxis` | `scene[id].rotate_on_axis(Vec3::X, a)` |
| `obj.lookAt(x,y,z)` (mesh/group/light) | `scene.look_at(id, vec3(x,y,z))` |
| `obj.visible = false` | `scene[id].visible = false` |
| `obj.castShadow` / `receiveShadow` | `scene[id].cast_shadow` / `.receive_shadow` |
| `obj.renderOrder` | `scene[id].render_order` (transparent sorting) |
| `obj.getWorldPosition(v)` / `matrixWorld` | `scene.world_position(id)` / `scene.world_matrix(id)` |
| `mesh.material.opacity = x` | `scene.mat_mut(scene[id].material().unwrap()).opacity = x` (or keep the `MatId`) |
| `new PerspectiveCamera(fov, aspect, near, far)` | `PerspectiveCamera::new(fov, aspect, near, far)` |
| `camera.position.set()` / `camera.lookAt()` | `cam.position = vec3(..)` / `cam.look_at(vec3(..))` |
| `camera.zoom`, `camera.up` | `cam.zoom`, `cam.up` |
| `vector.project(camera)` | `cam.project(v)` (NDC) |
| `new WebGLRenderer({alpha:true})`, `setSize` | `Renderer::new(w, h)` |
| `renderer.setClearColor(c, a)` | `r.set_clear_color(c, a)` |
| `renderer.setPixelRatio(n)` | n/a; the output size is the pixel size. Use `r.supersample` (default 2) for AA |
| `renderer.outputColorSpace = SRGBColorSpace` | `r.output_srgb = true` (default) |
| `renderer.toneMapping = ACESFilmicToneMapping` | `r.tone_mapping = ToneMapping::AcesFilmic` (also `Linear`, `Reinhard`, `None`) |
| `renderer.toneMappingExposure` | `r.tone_mapping_exposure` |
| `renderer.shadowMap.enabled` / `.type` | `r.shadows` / `r.shadow_type` (`Basic`, `Pcf`, `PcfSoft`) |
| `renderer.render(scene, camera)` | `r.render(&scene, &cam) -> Pixmap` |
| `scene.background = new Color(c)` | `scene.background = Some(c)` |
| `scene.fog = new Fog(c, near, far)` | `scene.fog = Some(Fog::Linear { color, near, far })` |
| `scene.fog = new FogExp2(c, d)` | `scene.fog = Some(Fog::Exp2 { color, density })` |
| `scene.fog.color.set(x)` / `.near` / `.far` | match `Fog::Linear { color, near, far }` and reassign |
| `scene.environment = pmrem.fromScene(new RoomEnvironment())` + `environmentIntensity` | `scene.environment = Some(Environment::room(intensity))` (approximation, see below) |
| `new AmbientLight(c, i)` | `Light::Ambient { color, intensity }` |
| `new HemisphereLight(sky, ground, i)` | `Light::Hemisphere { sky, ground, intensity }` (up = node position, default +Y) |
| `new DirectionalLight(c, i)`; `.target.position` | `Light::Directional { color, intensity, target, shadow }`; set the node position |
| `light.shadow.mapSize.set(n,n)` | `Shadow { map_size: n, .. }` |
| `light.shadow.camera.left/right/top/bottom/near/far` | `Shadow { left, right, top, bottom, near, far, .. }` |
| `light.shadow.bias / normalBias / radius` | `Shadow { bias, normal_bias, radius, .. }` |
| `new PointLight(c, i, distance, decay)` | `Light::Point { color, intensity, distance, decay }` |
| `scene[id].light_mut()` | change light intensity or colour per frame |
| `new MeshBasicMaterial({...})` | `Material::basic(color)` |
| `new MeshLambertMaterial({...})` | `Material::lambert(color)` |
| `new MeshPhongMaterial({...})` | `Material::phong(color).shininess(s)` |
| `new MeshStandardMaterial({roughness, metalness})` | `Material::standard(color).roughness(r).metalness(m)` |
| `new MeshToonMaterial({gradientMap})` | `Material::toon(color).gradient(vec![90./255., 175./255., 1.0])` (the app's 3-texel `DataTexture`) |
| `ShaderMaterial` sky dome (`top/mid/low` uniforms) | `Material::sky_gradient(top, mid, low)` on a `Geometry::sphere(R, 12, 8)` |
| `{ color }` / `.color.set()` | `.color = Color::..` |
| `{ emissive, emissiveIntensity }` | `.emissive(c, i)` / `.emissive_intensity = ` |
| `{ map: tex }` | `.map(Arc::new(Texture::from_pixmap(&pixmap)))` |
| `{ transparent: true, opacity }` | `.opacity(o)` (sets transparent) / `.transparent(bool)` |
| `{ side: DoubleSide / BackSide }` | `.double_sided()` / `.side(Side::Back)` |
| `{ flatShading: true }` | `.flat()` |
| `{ depthWrite: false }`, `{ depthTest }` | `.depth_write(false)`, `.depth_test(b)` |
| `{ fog: false }` | `.no_fog()` |
| `{ alphaTest }` | `.alpha_test(a)` (only honoured on transparent materials) |
| `{ toneMapped: false }` | `.tone_mapped(false)` |
| `new CanvasTexture(canvas)`; `colorSpace = SRGBColorSpace` | `Texture::from_pixmap(&pix)` (sRGB) or `from_pixmap_space(&pix, false)` |
| `new DataTexture(bytes, w, h)` | `Texture::from_rgba8(w, h, &rgba, srgb)` |
| `tex.wrapS = tex.wrapT = RepeatWrapping; tex.repeat.set(x,y)` | `tex.repeating(x, y)` or the fields `wrap_s`, `wrap_t`, `repeat`, `offset` |
| `tex.magFilter = tex.minFilter = NearestFilter` | `tex.nearest()` (the default is linear + mipmaps) |
| `new BoxGeometry(w,h,d,ws,hs,ds)` | `Geometry::box_geometry(w,h,d,ws,hs,ds)` / `Geometry::cube(w,h,d)` |
| `new PlaneGeometry(w,h,ws,hs)` | `Geometry::plane(w,h,ws,hs)` |
| `new SphereGeometry(r,ws,hs, phiS, phiL, thS, thL)` | `Geometry::sphere(r,ws,hs)` / `sphere_full(..)` |
| `new CylinderGeometry(rt,rb,h,rs,hs,open,thS,thL)` | `Geometry::cylinder(rt,rb,h,rs)` / `cylinder_full(..)` |
| `new ConeGeometry(r,h,rs)` | `Geometry::cone(r,h,rs)` |
| `new CircleGeometry(r,seg,thS,thL)` | `Geometry::circle(r,seg)` / `circle_full(..)` |
| `new RingGeometry(in,out,thSeg,phiSeg,thS,thL)` | `Geometry::ring(in,out,thSeg)` / `ring_full(..)` |
| `new TorusGeometry(r,tube,rs,ts,arc)` | `Geometry::torus(r,tube,rs,ts,arc)` |
| `new IcosahedronGeometry(r, detail)` | `Geometry::icosahedron(r, detail)` (also `octahedron`, `dodecahedron`, `tetrahedron`) |
| `new LatheGeometry(points, seg, phiS, phiL)` | `Geometry::lathe(&[[x,y],..], seg, phiS, phiL)` |
| `new CapsuleGeometry(r, len, capSeg, radSeg)` (r170) | `Geometry::capsule(r, len, capSeg, radSeg)` |
| `new RoundedBoxGeometry(w,h,d,seg,radius)` (addon) | `Geometry::rounded_box(w,h,d,seg,radius)` |
| `new Shape(); moveTo/lineTo/quadraticCurveTo/bezierCurveTo/absarc/closePath` | `Shape::new()` with the same methods in snake_case |
| `new ShapeGeometry(shape, curveSegments)` | `Geometry::shape(&shape, 12)` |
| `new ExtrudeGeometry(shape, {depth, bevelEnabled:false})` | `Geometry::extrude(&shape, depth, 12)` |
| `new BufferGeometry(); setAttribute("position", ...)` | `Geometry::from_triangles(positions, Some(indices))` |
| `geo.translate/rotateX/rotateY/rotateZ/scale` | `.translate(..)`, `.rotate_x(a)`, `.rotate_y(a)`, `.rotate_z(a)`, `.scale(..)` (builder style) |
| `geo.applyMatrix4(m)` / `computeVertexNormals()` / `toNonIndexed()` | `apply_matrix(&m)` / `compute_vertex_normals()` / `to_non_indexed()` |
| `mergeGeometries([...])` | `Geometry::merge(&[..])` |
| `new Points(geo, new PointsMaterial({color,size,sizeAttenuation}))` | `scene.points(parent, positions, color, size, size_attenuation)` (square points) |
| `THREE.MathUtils.degToRad` | `deg(d)` |
| `new Vector3` / `Quaternion` / `Euler` / `Matrix4` | `Vec3`, `Quat`, `Euler`, `Mat4` (`dot`, `cross`, `normalize`, `lerp`, `apply_quat`, `slerp`, `inverse`, `look_at`, `perspective`, ...) |

## What the old scenes use (survey of `deobfuscated.js` 83430–104444)
- **Geometry:** Box (most common), Plane, Sphere, Cylinder, Cone, Circle, Ring, Torus, Icosahedron/Octahedron/Dodecahedron (detail 0/1, flat-shaded rocks and foliage), Capsule,
  RoundedBox (addon), ExtrudeGeometry from a `Shape` without bevel (roof gables), ShapeGeometry (flags), and a custom BufferGeometry used for star `Points`.
  There are many `geo.translate`/`rotateY` calls. Lathe appears only inside Capsule.
- **Materials:** MeshStandard (roughness, a little metalness, emissive plus animated `emissiveIntensity` for windows and lamps, flatShading, `map`), MeshBasic
  (unlit glows, transparent with `depthWrite:false`), MeshLambert (`flatShading`, ps2 look), MeshToon with a 3-texel nearest `DataTexture` gradient, a sky-dome
  `ShaderMaterial` (top/mid/low gradient, BackSide, `fog:false`), PointsMaterial (`sizeAttenuation:false`), plus `side: DoubleSide`/`BackSide`, `transparent`, `opacity`.
- **Textures:** canvas textures (`colorSpace = SRGB`, `RepeatWrapping`, `repeat.set(…)` up to 300×300, `NearestFilter` for pixel-art looks).
- **Lights:** Directional (often casting shadows with mapSize 512–2048, `radius`, `bias`, `normalBias`, and explicit shadow camera bounds), Hemisphere, Point (distance/decay,
  for lamps and fires), and Ambient. No SpotLight or RectAreaLight.
- **Scene:** linear `Fog` with its colour and near/far animated per frame, and `scene.environment` from RoomEnvironment with intensity 0.22–0.55.
- **Renderer:** `setPixelRatio(1)`, `setClearColor(c, 0|1)`, `outputColorSpace = SRGB`, `toneMapping = ACESFilmic` with exposure 1.05, `shadowMap.type` PCF or PCFSoft.
- **Other:** Groups with nested transforms, `camera.lookAt`, InstancedMesh (`setMatrixAt` for grass), Points (stars). No sprites, `Line`/`EdgesGeometry` or post-processing were found.

## Approximations and gaps
- **MeshStandardMaterial** uses Lambert diffuse plus normalised Blinn-Phong specular with exponent `2/α²−2` (α = roughness²) and F0 = mix(0.04, colour, metalness),
  instead of GGX. Highlights are slightly softer or sharper than in three.
- **Environment (RoomEnvironment PMREM)** is a uniform grey radiance (`Environment::room`, 0.75 linear) plus Karis' analytic env-BRDF. It has no directional variation and no reflections.
- **Shadows** are supported for directional lights only, with a 3×3 bilinear PCF that scales by `radius` for `Pcf`. Point-light shadows are not implemented.
  As in three, the opposite face side is rendered into the shadow map.
- Spot lights, `vertexColors`, multi-material groups (material arrays), normal, bump, roughness and emissive maps, sprites, lines, wireframe, `polygonOffset`,
  holes in `Shape`, and Extrude bevels are not implemented.
- `alphaTest` is applied only on transparent materials. Opaque alpha-tested cut-outs should be made transparent.
- Points are drawn as squares, which is the default for three's PointsMaterial without a map.
- Transparent objects are sorted per object, back to front, by `renderOrder` and then distance, as three does. Triangles within an object are not sorted.
- Depth uses a 1/w buffer, which gives good precision for coplanar decals. The far plane rejects only whole triangles.
- Opaque materials with `depth_write = false` are drawn first, as a background layer, which matches the usual sky-dome use.
