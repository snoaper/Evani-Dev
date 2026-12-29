# Rigid spheres and boxes

Enable the `bodies` feature on `evani-physics`. Use the same `Bodies` world for
both shapes. Step it once per fixed simulation tick, usually 1/60 s.

| Shape | Moving body | Fixed obstacle |
| --- | --- | --- |
| Oriented box | `Body::dynamic(pos, half, mass)` | `Body::fixed(pos, half)` |
| Solid sphere | `Body::sphere(pos, radius, mass)` | `Body::fixed_sphere(pos, radius)` |

Positions are centres in metres. Supply positive radii in metres and masses
in kg. A sphere exposes `half = [radius; 3]` for sizing and buoyancy.
`body.radius()` returns `Some(radius)` for either sphere and `None` for a box,
including a cube. Rebuild a body when resizing it so its inertia stays correct.

```rust
use evani_physics::bodies::{Bodies, Body, Config};

let mut world = Bodies::new();
world.ground = Some(0.0);
world.add(Body::fixed([2.0, 0.5, 0.0], [0.1, 0.5, 1.0]));
let centre = [0.0, 0.4, 0.0];
let ball = world.add(Body::sphere(centre, 0.4, 2.0));
world.apply_impulse(ball, centre, [3.0, 0.0, 0.0]);
world.step(1.0 / 60.0, &Config::default());
let pose = &world.bodies[ball];
assert!(pose.is_valid() && pose.ang[2] < 0.0);
```

A sphere has solid-body inertia `2 m r² / 5`. A centre impulse starts it
sliding. Friction turns the slide into a roll. An off-centre impulse also
changes the spin immediately. Draw the centre and `rot` quaternion in
`[x, y, z, w]` order. Turning the sphere leaves the contact radius unchanged.

Use `accel` for a one-step pull such as lift or drag. The [sleep and wake
rules](MECHANICS.md#the-grey-boxes) apply to both shapes. A game-controlled
mover can call `push_sphere`, `stand_sphere` or `bounce_sphere` against both.
When replacing a cubical collider, check the timing of glancing hits. Two
spheres touch when their centre distance reaches the sum of their radii.
A mover reports a hit once they overlap.

Contacts are discrete. A fast body can cross a thin obstacle between steps.
Choose speeds and collider thicknesses accordingly or use smaller fixed steps
and reapply continuous pulls on each step. The optional ground plane only
participates in rigid body contacts. A mover handles its own ground response.

## Bad input

Check `body.is_valid()` before sending externally supplied poses to a renderer.
The solver skips bodies with non-finite state or unusable sizes. They retain
their indices for repair, and their invalid fields remain visible to the caller.
The next valid step consumes a bad one-step acceleration. Use `rotated` to repair
an orientation and replace the body to repair a mass or dimensions.

Non-finite impulse or mover arguments have no effect. A non-finite ground
height disables the plane. A non-positive or non-finite time step, non-finite
settings or negative friction skip the entire step and leave pending pulls
intact. Run `cargo test -p evani-physics --features bodies` to check these cases.
