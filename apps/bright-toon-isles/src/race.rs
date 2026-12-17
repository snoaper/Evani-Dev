//! The Sunbend roadster. All dimensions below are physical local coordinates.
//! The whole assembly follows the kit pose, including hops and wheel rotation.
use super::{
    Finish, Mesh, MeshId, MeshInstance, MeshLibrary, Player, RenderWorld, TAU, WHITE, mesh,
    quat_axis_angle,
};
use evani_look_bright_toon::geometry::coachwork::{barrel, loft, slick};
use evani_render::math::quat_mul;
use evani_world_engram::contour::{rounded_box, sweep};
use std::f32::consts::FRAC_PI_2;

type V = [f32; 3];
type Tint = [f32; 4];
const X: V = [1., 0., 0.];
const Y: V = [0., 1., 0.];
const Z: V = [0., 0., 1.];
const CRIMSON: Tint = [1.19, 0.61, 0.77, 1.];
const MERLOT: Tint = [0.47, 0.26, 0.46, 1.];
const RUBBER: Tint = [1.15, 1.17, 1.35, 1.];
const INK: Tint = [0.19, 0.16, 0.28, 1.];
const SILVER: Tint = [0.91, 0.91, 1.14, 1.];
const HONEY: Tint = [1.66, 1.26, 0.92, 1.];
const CREAM: Tint = [1.26, 1.29, 1.33, 1.];
const FOX: Tint = [1.14, 0.117, 0.016, 1.];

struct Studio<'a> {
    library: &'a mut MeshLibrary,
    smooth: MeshId,
    parts: Vec<MeshInstance>,
}

impl Studio<'_> {
    fn cast(&mut self, form: Mesh) -> MeshId {
        self.library.add(form).unwrap_or(MeshId::SPHERE)
    }

    fn detail(&mut self, form: Mesh, finish: Finish, tint: Tint) {
        let id = self.cast(form);
        self.parts.push(mesh(id, finish, [0.; 3], [1.; 3], tint));
    }

    fn ball(&mut self, p: V, size: V, finish: Finish, tint: Tint) {
        self.parts.push(mesh(self.smooth, finish, p, size, tint));
    }

    fn fitting(&mut self, id: MeshId, p: V, finish: Finish, tint: Tint, q: [f32; 4]) {
        let mut part = mesh(id, finish, p, [1.; 3], tint);
        part.rotation = q;
        self.parts.push(part);
    }

    fn skin(&mut self, curve: &[[f32; 5]], power: f32, finish: Finish, tint: Tint) {
        self.detail(loft(curve, power, false), finish, tint);
    }

    fn welt(&mut self, path: &[(V, f32)], finish: Finish, tint: Tint) {
        self.detail(sweep(path, 20), finish, tint);
    }

    fn chassis(&mut self) {
        // The shoulder sweeps down behind the seat, revealing a recessed
        // bucket. The low diffuser sits in the shadow of the rear overhang.
        self.skin(
            &[
                [-1.226, 0., 0.47, 0.30, 0.105],
                [-1.211, 0., 0.47, 0.441, 0.184],
                [-1.179, 0., 0.47, 0.516, 0.224],
                [-1.123, 0., 0.47, 0.564, 0.257],
                [-1.035, 0., 0.472, 0.594, 0.281],
                [-0.862, 0., 0.478, 0.619, 0.304],
                [-0.686, 0., 0.475, 0.634, 0.303],
                [-0.557, 0., 0.456, 0.639, 0.28],
                [-0.431, 0., 0.394, 0.634, 0.218],
                [-0.213, 0., 0.365, 0.628, 0.192],
                [0.266, 0., 0.374, 0.635, 0.213],
                [0.542, 0., 0.413, 0.646, 0.254],
                [0.747, 0., 0.456, 0.63, 0.292],
                [0.957, 0., 0.435, 0.604, 0.266],
                [1.14, 0., 0.405, 0.55, 0.205],
                [1.268, 0., 0.367, 0.479, 0.145],
                [1.349, 0., 0.348, 0.359, 0.083],
                [1.372, 0., 0.343, 0.174, 0.046],
            ],
            3.58,
            Finish::Lacquer,
            CRIMSON,
        );
        self.skin(
            &[
                [-1.146, 0., 0.251, 0.39, 0.042],
                [-1.095, 0., 0.22, 0.501, 0.079],
                [-0.86, 0., 0.191, 0.578, 0.095],
                [0.0, 0., 0.176, 0.605, 0.071],
                [0.83, 0., 0.185, 0.587, 0.082],
                [1.252, 0., 0.244, 0.454, 0.067],
                [1.371, 0., 0.297, 0.228, 0.033],
            ],
            3.8,
            Finish::Lacquer,
            MERLOT,
        );
        self.ball([0., 0.566, 0.013], [1.17, 0.163, 1.31], Finish::Rubber, INK);
        self.ball(
            [0., 0.621, -0.076],
            [0.92, 0.158, 1.06],
            Finish::Rubber,
            RUBBER,
        );
        let ring = |dr: f32, h: f32, r: f32| {
            (0..=96)
                .map(|i| {
                    let (s, c) = (i as f32 * TAU / 96.).sin_cos();
                    (
                        [
                            (0.537 + dr) * s,
                            h + 0.112 * c * c,
                            (0.606 + dr) * c + 0.037,
                        ],
                        r,
                    )
                })
                .collect::<Vec<_>>()
        };
        self.welt(&ring(0., 0.627, 0.074), Finish::Lacquer, CRIMSON);
        self.welt(
            &ring(-0.035, 0.673, 0.027),
            Finish::Rubber,
            [1.12, 0.965, 1.06, 1.],
        );
        self.welt(&ring(-0.011, 0.699, 0.009), Finish::Steel, SILVER);
        // Long, pinched running boards feed into the front wheel arches.
        for s in [-1., 1.] {
            self.skin(
                &[
                    [-0.971, 0.538 * s, 0.554, 0.06, 0.121],
                    [-0.878, 0.553 * s, 0.552, 0.084, 0.184],
                    [-0.72, 0.571 * s, 0.548, 0.097, 0.205],
                    [-0.54, 0.571 * s, 0.511, 0.105, 0.217],
                    [-0.361, 0.568 * s, 0.475, 0.151, 0.205],
                    [-0.183, 0.595 * s, 0.435, 0.199, 0.221],
                    [0.087, 0.617 * s, 0.412, 0.219, 0.243],
                    [0.29, 0.619 * s, 0.433, 0.179, 0.227],
                    [0.435, 0.592 * s, 0.476, 0.098, 0.218],
                    [0.761, 0.565 * s, 0.526, 0.071, 0.184],
                    [0.998, 0.523 * s, 0.511, 0.048, 0.109],
                ],
                2.85,
                Finish::Lacquer,
                [1.21, 0.65, 0.79, 1.],
            );
            // Open rear slicks, sculpted arches over the leading axle.
            let arch = (0..=48)
                .map(|i| {
                    let t = -1.24 + 2.46 * i as f32 / 48.;
                    let (u, v) = t.sin_cos();
                    let w = 0.16 + 0.052 * v;
                    [
                        0.816 + 0.467 * u,
                        s * (0.756 + 0.05 * v),
                        0.367 + 0.467 * v,
                        w,
                        0.069 + 0.03 * v,
                    ]
                })
                .collect::<Vec<_>>();
            self.skin(&arch, 2.73, Finish::Lacquer, CRIMSON);
            let edge: Vec<_> = arch
                .iter()
                .map(|&[z, x, y, w, _]| ([x + s * w, y - 0.017, z], 0.012))
                .collect();
            self.welt(&edge, Finish::Lacquer, MERLOT);
            self.welt(
                &[
                    ([0.53 * s, 0.28, 1.249], 0.047),
                    ([0.624 * s, 0.319, 1.224], 0.062),
                    ([0.77 * s, 0.402, 1.215], 0.084),
                    ([0.791 * s, 0.542, 1.206], 0.057),
                ],
                Finish::Lacquer,
                CRIMSON,
            );
            self.ball(
                [s * 0.387, 0.524, 1.164],
                [0.193, 0.107, 0.212],
                Finish::Steel,
                SILVER,
            );
            self.ball(
                [s * 0.399, 0.541, 1.185],
                [0.163, 0.091, 0.196],
                Finish::Plaster,
                WHITE,
            );
        }
        self.spoiler();
        self.pipes();
        self.controls();
    }

    fn spoiler(&mut self) {
        // The foil is a single cambered cross section with a rolled leading
        // lip. The end plates, gaskets and mounts have independent profiles.
        self.skin(
            &[
                [-1.078, 0., 1.069, 0.592, 0.042],
                [-1.065, 0., 1.067, 0.631, 0.071],
                [-1.038, 0., 1.061, 0.661, 0.093],
                [-0.993, 0., 1.055, 0.689, 0.101],
                [-0.904, 0., 1.047, 0.697, 0.097],
                [-0.792, 0., 1.036, 0.681, 0.077],
                [-0.722, 0., 1.032, 0.658, 0.045],
                [-0.694, 0., 1.034, 0.622, 0.018],
            ],
            5.5,
            Finish::Lacquer,
            [1.12, 0.45, 0.76, 1.],
        );
        let base = self.cast(rounded_box([0.153, 0.05, 0.215], 0.022, 8));
        let arm = self.cast(rounded_box([0.128, 0.244, 0.146], 0.035, 10));
        for s in [-1., 1.] {
            self.fitting(
                base,
                [s * 0.226, 0.783, -0.869],
                Finish::Rubber,
                INK,
                quat_axis_angle(X, 0.),
            );
            self.fitting(
                arm,
                [s * 0.226, 0.882, -0.877],
                Finish::Steel,
                [0.113, 0.081, 0.079, 1.],
                quat_axis_angle(X, -0.17),
            );
            let x = s * 0.648;
            self.skin(
                &[
                    [-1.104, x, 1.062, 0.039, 0.053],
                    [-1.098, x, 1.062, 0.069, 0.096],
                    [-1.069, x, 1.064, 0.089, 0.124],
                    [-1.011, x, 1.062, 0.098, 0.138],
                    [-0.905, x + 0.013 * s, 1.052, 0.095, 0.14],
                    [-0.786, x + 0.018 * s, 1.051, 0.089, 0.123],
                    [-0.702, x + 0.023 * s, 1.061, 0.076, 0.089],
                    [-0.677, x + 0.026 * s, 1.064, 0.047, 0.054],
                ],
                2.8,
                Finish::Lacquer,
                CRIMSON,
            );
            // Pressed deck lid joints follow the top and the rear return.
            self.welt(
                &[
                    ([s * 0.208, 0.783, -0.779], 0.005),
                    ([s * 0.202, 0.782, -0.862], 0.006),
                    ([s * 0.197, 0.754, -1.035], 0.0065),
                    ([s * 0.197, 0.727, -1.123], 0.006),
                    ([s * 0.197, 0.694, -1.179], 0.006),
                    ([s * 0.197, 0.652, -1.21], 0.005),
                    ([s * 0.197, 0.556, -1.227], 0.005),
                ],
                Finish::Lacquer,
                [0.21, 0.11, 0.13, 1.],
            );
        }
        let crease = (0..=48)
            .map(|i| {
                let t = i as f32 / 24. - 1.;
                (
                    [
                        0.55 * t,
                        0.528 - 0.024 * t * t,
                        -1.228 + 0.027 * t.powi(4) + 0.087 * t.powi(10),
                    ],
                    0.0058,
                )
            })
            .collect::<Vec<_>>();
        self.welt(&crease, Finish::Lacquer, MERLOT);
    }

    fn pipes(&mut self) {
        // Deep internal taper, a dark isolator and an independently polished
        // rolled lip. The bore remains open all the way back into the socket.
        let seat = self.cast(barrel(&[
            [0.155, -0.05],
            [0.178, -0.002],
            [0.172, 0.026],
            [0.159, 0.037],
            [0.132, 0.041],
            [0.123, 0.026],
            [0.122, -0.055],
        ]));
        let steel = self.cast(barrel(&[
            [0.139, -0.084],
            [0.152, -0.061],
            [0.156, -0.026],
            [0.158, 0.018],
            [0.157, 0.043],
            [0.153, 0.062],
            [0.145, 0.074],
            [0.134, 0.082],
            [0.121, 0.085],
            [0.11, 0.081],
            [0.103, 0.073],
            [0.099, 0.06],
            [0.096, 0.026],
            [0.096, -0.077],
        ]));
        let liner = self.cast(barrel(&[
            [0.106, -0.073],
            [0.108, 0.035],
            [0.103, 0.059],
            [0.099, 0.063],
            [0.094, 0.033],
            [0.083, -0.031],
            [0.046, -0.068],
        ]));
        let rim = self.cast(barrel(&[
            [0.154, -0.004],
            [0.16, 0.0],
            [0.159, 0.009],
            [0.151, 0.013],
        ]));
        let q = quat_axis_angle(X, -FRAC_PI_2);
        for s in [-1., 1.] {
            let x = s * 0.26;
            self.fitting(
                seat,
                [x, 0.373, -1.198],
                Finish::Lacquer,
                [0.23, 0.1, 0.1, 1.],
                q,
            );
            self.fitting(steel, [x, 0.373, -1.261], Finish::Steel, SILVER, q);
            self.fitting(
                rim,
                [x, 0.373, -1.266],
                Finish::Steel,
                [0.43, 0.43, 0.51, 1.],
                q,
            );
            self.fitting(
                liner,
                [x, 0.373, -1.261],
                Finish::Steel,
                [0.105, 0.092, 0.133, 1.],
                q,
            );
            self.ball(
                [x, 0.373, -1.232],
                [0.182, 0.182, 0.035],
                Finish::Rubber,
                INK,
            );
        }
    }

    fn controls(&mut self) {
        let steering = (0..=80)
            .map(|i| {
                let (sn, cs) = (TAU * i as f32 / 80.).sin_cos();
                ([sn * 0.369, 0.974 + cs * 0.32, 0.506 + cs * 0.105], 0.038)
            })
            .collect::<Vec<_>>();
        self.welt(&steering, Finish::Rubber, INK);
        self.welt(
            &[([0., 0.594, 0.717], 0.079), ([0., 0.973, 0.50], 0.057)],
            Finish::Steel,
            [0.22, 0.21, 0.27, 1.],
        );
        self.ball(
            [0., 0.973, 0.506],
            [0.211, 0.187, 0.124],
            Finish::Lacquer,
            CRIMSON,
        );
        for s in [-1., 1.] {
            self.welt(
                &[
                    ([0., 0.973, 0.506], 0.039),
                    ([s * 0.347, 1.041, 0.527], 0.029),
                ],
                Finish::Steel,
                SILVER,
            );
        }
    }

    // All four wheel sets use this local axle (+Y). Mirroring the axle
    // orientation keeps the concave side of the wheel facing outwards.
    fn wheel(&mut self) {
        self.detail(slick(), Finish::Rubber, RUBBER);
        for side in [-1., 1.] {
            let d = side * 0.16;
            self.detail(
                barrel(&[
                    [0.47, d - 0.012],
                    [0.477, d - 0.01],
                    [0.477, d + 0.01],
                    [0.47, d + 0.012],
                    [0.465, d + 0.008],
                    [0.465, d - 0.008],
                ]),
                Finish::Rubber,
                INK,
            );
        }
        self.detail(
            barrel(&[
                [0.277, -0.437],
                [0.296, -0.414],
                [0.297, 0.417],
                [0.311, 0.463],
                [0.311, 0.491],
                [0.306, 0.512],
                [0.287, 0.53],
                [0.259, 0.542],
                [0.239, 0.536],
                [0.225, 0.521],
                [0.214, 0.462],
                [0.204, 0.398],
                [0.187, 0.369],
                [0.151, 0.349],
                [0.147, -0.415],
            ]),
            Finish::Gold,
            HONEY,
        );
        self.detail(
            barrel(&[
                [0.218, 0.311],
                [0.218, 0.371],
                [0.198, 0.396],
                [0.174, 0.414],
                [0.102, 0.407],
                [0.057, 0.388],
                [0.048, 0.321],
            ]),
            Finish::Steel,
            [0.25, 0.14, 0.079, 1.],
        );
        self.detail(
            barrel(&[
                [0.283, 0.516],
                [0.287, 0.534],
                [0.274, 0.546],
                [0.26, 0.545],
                [0.248, 0.537],
                [0.249, 0.517],
            ]),
            Finish::Gold,
            [1.91, 1.77, 1.163, 1.],
        );
        self.detail(
            barrel(&[
                [0.093, 0.316],
                [0.102, 0.443],
                [0.097, 0.515],
                [0.084, 0.539],
                [0.066, 0.545],
                [0.046, 0.531],
                [0.044, 0.336],
            ]),
            Finish::Gold,
            HONEY,
        );
        let spoke = self.cast(loft(
            &[
                [0.041, 0., 0.477, 0.029, 0.032],
                [0.097, 0., 0.484, 0.043, 0.046],
                [0.142, 0.01, 0.467, 0.036, 0.04],
                [0.188, 0.021, 0.45, 0.032, 0.04],
                [0.225, 0.034, 0.456, 0.053, 0.042],
                [0.239, 0.041, 0.462, 0.046, 0.033],
            ],
            2.86,
            false,
        ));
        for n in 0..5 {
            let angle = TAU * n as f32 / 5.;
            self.fitting(
                spoke,
                [0.; 3],
                Finish::Gold,
                HONEY,
                quat_axis_angle(Y, angle),
            );
            let (s, c) = angle.sin_cos();
            self.ball(
                [s * 0.077, 0.537, c * 0.077],
                [0.023, 0.028, 0.023],
                Finish::Steel,
                SILVER,
            );
        }
        self.ball(
            [0., 0.506, 0.],
            [0.124, 0.105, 0.124],
            Finish::Steel,
            [0.59, 0.43, 0.251, 1.],
        );
        self.ball([0., -0.273, 0.], [0.349, 0.491, 0.349], Finish::Rubber, INK);
    }

    fn driver(&mut self) {
        // A low seated torso with the rolled hood pushed up at the nape.
        let green = [0.011, 0.531, 0.049, 1.];
        let fold = [0.008, 0.295, 0.033, 1.];
        self.detail(
            loft(
                &[
                    [0.574, 0., -0.045, 0.25, 0.193],
                    [0.636, 0., -0.049, 0.348, 0.278],
                    [0.721, 0., -0.055, 0.339, 0.293],
                    [0.804, 0., -0.038, 0.351, 0.282],
                    [0.914, 0., -0.01, 0.396, 0.276],
                    [0.982, 0., 0.008, 0.386, 0.271],
                    [1.046, 0., 0.023, 0.302, 0.231],
                    [1.137, 0., 0.067, 0.241, 0.196],
                ],
                2.14,
                true,
            ),
            Finish::Plaster,
            green,
        );
        self.detail(
            loft(
                &[
                    [0.813, 0.053, -0.271, 0.041, 0.062],
                    [0.852, 0.046, -0.276, 0.164, 0.105],
                    [0.926, 0.035, -0.275, 0.283, 0.159],
                    [1.021, 0.018, -0.247, 0.361, 0.218],
                    [1.099, 0.003, -0.207, 0.386, 0.248],
                    [1.177, -0.013, -0.179, 0.351, 0.227],
                    [1.236, -0.018, -0.143, 0.253, 0.142],
                    [1.255, -0.023, -0.116, 0.135, 0.072],
                ],
                2.23,
                true,
            ),
            Finish::Plaster,
            [0.014, 0.619, 0.045, 1.],
        );
        let collar = |offset: f32, radius: f32| {
            (0..=48)
                .map(|k| {
                    let a = -1.97 + 3.94 * k as f32 / 48.;
                    let (s, c) = a.sin_cos();
                    (
                        [
                            0.382 * s - 0.008,
                            1.073 + c * 0.089 + offset + 0.03 * s,
                            -0.123 - 0.285 * c,
                        ],
                        radius * (1. + c * 0.22),
                    )
                })
                .collect::<Vec<_>>()
        };
        self.welt(&collar(-0.027, 0.061), Finish::Plaster, fold);
        self.welt(
            &collar(0.012, 0.069),
            Finish::Plaster,
            [0.009, 0.675, 0.053, 1.],
        );
        self.welt(
            &[
                ([0.056, 0.844, -0.37], 0.006),
                ([0.036, 0.927, -0.435], 0.006),
                ([0.018, 1.019, -0.466], 0.007),
                ([0.015, 1.121, -0.45], 0.006),
            ],
            Finish::Plaster,
            fold,
        );
        for s in [-1., 1.] {
            // Sleeves arch round the bucket. Two squeezed folds and the
            // ribbed cuff frame each paw at the steering rim.
            let k = s * 0.014;
            self.skin(
                &[
                    [-0.179, s * 0.259, 0.943, 0.075, 0.068],
                    [-0.082, s * 0.311, 0.95, 0.103, 0.119],
                    [0.044, s * 0.356, 0.922, 0.115, 0.12],
                    [0.117, s * 0.382, 0.891, 0.105, 0.109],
                    [0.193, s * 0.405, 0.893, 0.117, 0.116],
                    [0.256, s * 0.403, 0.929, 0.091, 0.099],
                    [0.284, s * 0.397, 0.945, 0.103, 0.108],
                    [0.343, s * 0.381, 0.983, 0.098, 0.096],
                    [0.389, s * 0.373, 1.014 + k, 0.072, 0.08],
                ],
                2.06,
                Finish::Plaster,
                green,
            );
            self.ball(
                [s * 0.368, 1.013 + k, 0.392],
                [0.192, 0.193, 0.125],
                Finish::Plaster,
                fold,
            );
            self.ball(
                [s * 0.346, 1.056 + k, 0.466],
                [0.201, 0.172, 0.199],
                Finish::Plaster,
                FOX,
            );
            for j in 0..3 {
                self.ball(
                    [
                        s * (0.296 + 0.047 * j as f32),
                        1.106 + k,
                        0.51 - 0.016 * j as f32,
                    ],
                    [0.073, 0.089, 0.098],
                    Finish::Plaster,
                    [1.21, 0.19, 0.025, 1.],
                );
            }
        }
        // Brush rests along the passenger side, below the driver's collar.
        self.skin(
            &[
                [-0.597, 0.294, 0.919, 0.096, 0.093],
                [-0.515, 0.31, 0.885, 0.148, 0.148],
                [-0.404, 0.314, 0.845, 0.161, 0.145],
                [-0.283, 0.274, 0.774, 0.137, 0.126],
                [-0.178, 0.185, 0.697, 0.098, 0.09],
                [-0.085, 0.096, 0.665, 0.072, 0.07],
            ],
            2.09,
            Finish::Plaster,
            FOX,
        );
        self.skin(
            &[
                [-0.655, 0.209, 1.027, 0.009, 0.009],
                [-0.634, 0.251, 0.997, 0.069, 0.067],
                [-0.587, 0.293, 0.948, 0.122, 0.104],
                [-0.523, 0.308, 0.9, 0.151, 0.147],
                [-0.487, 0.307, 0.881, 0.15, 0.142],
            ],
            2.04,
            Finish::Plaster,
            CREAM,
        );
    }

    fn head(&mut self) {
        // Profile relative to the neck pivot. Widen the cheeks just above
        // the cream mask and ease the forehead into the roots of the ears.
        self.detail(
            loft(
                &[
                    [-0.334, 0., 0.034, 0.163, 0.131],
                    [-0.298, 0., 0.041, 0.309, 0.233],
                    [-0.218, 0., 0.033, 0.413, 0.332],
                    [-0.136, 0., 0.021, 0.466, 0.383],
                    [-0.04, 0., 0.004, 0.478, 0.411],
                    [0.064, 0., 0., 0.462, 0.418],
                    [0.164, 0., -0.003, 0.412, 0.383],
                    [0.24, 0., -0.012, 0.335, 0.314],
                    [0.304, 0., -0.013, 0.241, 0.237],
                    [0.344, 0., -0.019, 0.129, 0.132],
                    [0.357, 0., -0.02, 0.041, 0.046],
                ],
                2.06,
                true,
            ),
            Finish::Plaster,
            FOX,
        );
        for s in [-1., 1.] {
            self.detail(
                loft(
                    &[
                        [0.093, 0.245 * s, -0.006, 0.137, 0.103],
                        [0.178, 0.251 * s, -0.025, 0.185, 0.15],
                        [0.254, 0.279 * s, -0.035, 0.177, 0.147],
                        [0.343, 0.314 * s, -0.047, 0.146, 0.123],
                        [0.448, 0.361 * s, -0.065, 0.1, 0.087],
                        [0.512, 0.388 * s, -0.076, 0.062, 0.056],
                        [0.549, 0.401 * s, -0.078, 0.033, 0.031],
                        [0.559, 0.404 * s, -0.079, 0.012, 0.012],
                    ],
                    2.37,
                    true,
                ),
                Finish::Plaster,
                [0.91, 0.073, 0.024, 1.],
            );
            self.detail(
                loft(
                    &[
                        [0.214, 0.29 * s, 0.089, 0.092, 0.026],
                        [0.277, 0.297 * s, 0.092, 0.114, 0.031],
                        [0.371, 0.34 * s, 0.051, 0.084, 0.024],
                        [0.456, 0.379 * s, 0.009, 0.042, 0.021],
                        [0.495, 0.39 * s, -0.019, 0.015, 0.014],
                    ],
                    2.06,
                    true,
                ),
                Finish::Plaster,
                [1.18, 0.406, 0.245, 1.],
            );
            self.skin(
                &[
                    [-0.188, 0.41 * s, -0.134, 0.011, 0.012],
                    [-0.086, 0.399 * s, -0.162, 0.066, 0.06],
                    [0.018, 0.364 * s, -0.177, 0.122, 0.096],
                    [0.113, 0.312 * s, -0.189, 0.167, 0.121],
                    [0.223, 0.264 * s, -0.193, 0.195, 0.139],
                    [0.329, 0.219 * s, -0.197, 0.193, 0.133],
                    [0.427, 0.161 * s, -0.185, 0.149, 0.111],
                    [0.486, 0.089 * s, -0.162, 0.101, 0.079],
                ],
                2.0,
                Finish::Plaster,
                CREAM,
            );
            for i in 0..3 {
                let d = i as f32;
                self.skin(
                    &[
                        [
                            -0.161 - 0.023 * d,
                            (0.488 - d * 0.012) * s,
                            -0.116 - 0.041 * d,
                            0.005,
                            0.004,
                        ],
                        [
                            -0.088,
                            (0.454 - 0.013 * d) * s,
                            -0.142 - 0.033 * d,
                            0.028,
                            0.025,
                        ],
                        [
                            0.012,
                            (0.414 - 0.014 * d) * s,
                            -0.154 - 0.028 * d,
                            0.069,
                            0.052,
                        ],
                        [0.081, 0.385 * s, -0.173 - 0.023 * d, 0.074, 0.053],
                    ],
                    2.,
                    Finish::Plaster,
                    CREAM,
                );
            }
            self.ball(
                [0.189 * s, 0.042, 0.372],
                [0.166, 0.198, 0.121],
                Finish::Plaster,
                WHITE,
            );
            self.ball(
                [0.197 * s, 0.039, 0.425],
                [0.089, 0.136, 0.054],
                Finish::Rubber,
                INK,
            );
            self.ball(
                [0.192 * s, 0.067, 0.451],
                [0.024, 0.032, 0.017],
                Finish::Plaster,
                WHITE,
            );
        }
        self.ball(
            [0., -0.145, 0.453],
            [0.326, 0.205, 0.205],
            Finish::Plaster,
            CREAM,
        );
        self.ball(
            [0., -0.081, 0.539],
            [0.149, 0.105, 0.103],
            Finish::Rubber,
            INK,
        );
    }
}

pub(super) struct Race {
    shell: Vec<MeshInstance>,
    wheel: Vec<MeshInstance>,
    driver: Vec<MeshInstance>,
    head: Vec<MeshInstance>,
}

fn place([x, y, z]: V, yaw: f32, [u, v, w]: V) -> V {
    let (s, c) = yaw.sin_cos();
    [x + c * u + s * w, y + v, z - s * u + c * w]
}

fn mount(out: &mut Vec<MeshInstance>, parts: &[MeshInstance], origin: V, yaw: f32) {
    let q = quat_axis_angle(Y, yaw);
    for &source in parts {
        let mut part = source;
        part.position = place(origin, yaw, source.position);
        part.rotation = quat_mul(q, source.rotation);
        out.push(part);
    }
}

impl Race {
    pub(super) fn install(library: &mut MeshLibrary) -> Self {
        let smooth = library
            .add(evani_render::mesh::sphere(56, 36))
            .unwrap_or(MeshId::SPHERE);
        let mut studio = Studio {
            library,
            smooth,
            parts: Vec::new(),
        };
        studio.chassis();
        let shell = std::mem::take(&mut studio.parts);
        studio.wheel();
        let wheel = std::mem::take(&mut studio.parts);
        studio.driver();
        let driver = std::mem::take(&mut studio.parts);
        studio.head();
        Self {
            shell,
            wheel,
            driver,
            head: studio.parts,
        }
    }

    pub(super) fn draw(&self, render: &mut RenderWorld, player: &Player, time: f32) {
        let kart = &player.kart;
        let mut origin = kart.pos;
        origin[1] += kart.hop;
        let yaw = kart.yaw;
        mount(&mut render.meshes, &self.shell, origin, yaw);
        for side in [-1., 1.] {
            for (x, z, diameter, width) in
                [(0.926, -0.753, 0.831, 0.539), (0.842, 0.816, 0.718, 0.398)]
            {
                let anchor = place(origin, yaw, [side * x, diameter * 0.5, z]);
                let wheel_yaw = yaw
                    - if z > 0. {
                        player.dynamics.suspension.steering
                    } else {
                        0.
                    };
                let axle = quat_mul(
                    quat_axis_angle(Y, wheel_yaw),
                    quat_axis_angle(Z, -side * (FRAC_PI_2 - 0.074)),
                );
                let angle =
                    (2.0 * player.axle_travel / f64::from(diameter)) % std::f64::consts::TAU;
                let spin = quat_axis_angle(Y, side * angle as f32);
                let (s, c) = (side * angle as f32).sin_cos();
                for &source in &self.wheel {
                    let mut part = source;
                    let [u, v, w] = part.position;
                    let lateral = (c * u + s * w) * diameter;
                    let axial = v * width;
                    let (sn, cs) = (-side * (FRAC_PI_2 - 0.074)).sin_cos();
                    part.position = place(
                        anchor,
                        wheel_yaw,
                        [
                            cs * lateral - sn * axial,
                            sn * lateral + cs * axial,
                            (-s * u + c * w) * diameter,
                        ],
                    );
                    part.rotation = quat_mul(axle, quat_mul(spin, part.rotation));
                    part.scale = [
                        part.scale[0] * diameter,
                        part.scale[1] * width,
                        part.scale[2] * diameter,
                    ];
                    render.meshes.push(part);
                }
                render.draw_blob([anchor[0], kart.pos[1], anchor[2]], width * 0.74);
            }
        }
        render.draw_blob(kart.pos, 0.886);
        if player.driving || player.viewpoint == Some(1) {
            mount(&mut render.meshes, &self.driver, origin, yaw);
            let bob = 0.007 * (time * 3.1).sin();
            mount(
                &mut render.meshes,
                &self.head,
                place(origin, yaw, [-0.037, 1.501 + bob, 0.064]),
                yaw - 0.445,
            );
        }
    }
}

#[cfg(feature = "bright-toon-effects")]
pub(super) fn wake(out: &mut Vec<MeshInstance>, player: &Player, time: f32) {
    let kart = &player.kart;
    if !player.driving || kart.hop > 0.065 {
        return;
    }
    // Small paired exhaust pulses at idle become tyre dust as speed rises.
    let travel = (kart.speed.abs() * 0.19).min(1.);
    for side in [-1., 1.] {
        for j in 0..8 {
            let t = (time * (1.13 + 0.3 * travel) + j as f32 / 8. + side * 0.064).rem_euclid(1.);
            let swell = (std::f32::consts::PI * t).sin();
            let x = side * (0.331 + 0.42 * t + 0.118 * (t * 13.).sin() + 0.36 * travel);
            let y = 0.117 + 0.057 * swell + 0.079 * (8. * t + side).cos().abs();
            let z = -1.24 - t * (1.24 + travel);
            let d = (0.164 + 0.086 * (j % 3) as f32 * 0.5 + 0.13 * travel) * swell;
            if d < 0.018 {
                continue;
            }
            let mut puff = mesh(
                MeshId::SPHERE,
                Finish::Plaster,
                place(kart.pos, kart.yaw, [x, y, z]),
                [d, d * 0.94, d * (1.37 + travel)],
                [0.857, 1.202, 2.25, 0.77],
            );
            puff.rotation = quat_axis_angle(Y, kart.yaw + side * 0.144);
            out.push(puff);
        }
    }
}
