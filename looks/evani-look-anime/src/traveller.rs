use super::{Parts, Point, R, beam, between, orb, oval, point, rod};

pub(super) fn draw(o: &mut Parts, k: f32) {
    let hip = [0., (785.0 / 1000.0), 0.];
    let neck = [0., 1.218 - 0.082 * k, 0.238 * k];
    let waist = between(hip, neck, 0.28);
    oval(
        o,
        R::Ink,
        between(hip, neck, -0.2),
        between(hip, neck, 1.14),
        0.346,
        0.253,
    );
    oval(o, R::Cloth, hip, between(hip, neck, 1.11), 0.359, 0.261);
    rod(
        o,
        R::Skin,
        between(hip, neck, 0.91),
        [0., 1.35 - 0.083 * k, 0.31 * k],
        0.155,
    );
    for s in [-1., 1.] {
        let at = |x, y, z| [x * s, y, z];
        let leg = at(0.096, 0.78, 0.);
        // Load the nearer knee and extend the opposite toe through the leap.
        let (knee, ankle, elbow, fist) = if s < 0. {
            (
                at(0.125, 0.442 + 0.348 * k, 0.035 + 0.32 * k),
                at(0.118, 0.1 + 0.404 * k, 0.132 * k),
                at(0.295, 0.913 + 0.057 * k, -0.045 - 0.16 * k),
                at(0.327, 0.721 + 0.106 * k, 0.057 - 0.456 * k),
            )
        } else {
            (
                at(0.129, 0.442 + 0.086 * k, 0.036 - 0.288 * k),
                at(0.154, 0.1 + 0.184 * k, -0.527 * k),
                at(0.287, 0.913 + 0.079 * k, 0.004 + 0.364 * k),
                at(0.303, 0.717 + 0.474 * k, 0.059 + 0.474 * k),
            )
        };
        let shoulder = at(0.176, neck[1] - 0.041, neck[2] - 0.01);
        oval(
            o,
            R::Ink,
            between(leg, knee, -0.23),
            between(leg, knee, 1.23),
            0.155,
            0.157,
        );
        rod(o, R::Cloth, between(leg, knee, 0.54), knee, 0.13);
        rod(
            o,
            R::Trim,
            between(leg, knee, 0.61),
            between(leg, knee, 0.688),
            0.146,
        );
        orb(o, R::Roof, knee, [0.144, 0.133, 0.14]);
        rod(o, R::Ink, knee, ankle, 0.119);
        oval(
            o,
            R::Cloth,
            between(knee, ankle, -0.111),
            between(knee, ankle, 1.04),
            0.142,
            0.149,
        );
        rod(o, R::Trim, knee, between(knee, ankle, 0.10), 0.153);
        rod(
            o,
            R::Trim,
            between(knee, ankle, 0.758),
            between(knee, ankle, 0.835),
            0.13,
        );
        let toe = at(
            ankle[0] * s,
            ankle[1] - 0.046 - 0.091 * k,
            ankle[2] + 0.16 - 0.105 * k,
        );
        oval(
            o,
            R::Ink,
            between(ankle, toe, -0.49),
            between(ankle, toe, 1.25),
            0.144,
            0.131,
        );
        point(
            o,
            R::Trim,
            between(ankle, toe, 0.64),
            between(ankle, toe, 1.33),
            0.116,
            0.122,
        );

        rod(o, R::Skin, shoulder, elbow, 0.101);
        rod(o, R::Trim, shoulder, between(shoulder, elbow, 0.28), 0.138);
        orb(o, R::Cloth, shoulder, [0.174, 0.133, 0.187]);
        rod(
            o,
            R::Trim,
            between(shoulder, elbow, 0.73),
            between(shoulder, elbow, 0.84),
            0.122,
        );
        rod(o, R::Ink, elbow, fist, 0.096);
        oval(
            o,
            R::Cloth,
            between(elbow, fist, -0.23),
            between(elbow, fist, 0.99),
            0.121,
            0.122,
        );
        rod(
            o,
            R::Trim,
            between(elbow, fist, 0.70),
            between(elbow, fist, 0.85),
            0.116,
        );
        orb(o, R::Wood, fist, [0.115, 0.131, 0.117]);

        // Split overskirt with a dark lining, a gold piped edge and ivory panels.
        let edge = at(0.181, 0.591 + 0.112 * k, -0.061 - (159.0 / 1000.0) * k);
        let upper = at(0.048, waist[1] + 0.117, waist[2]);
        point(o, R::Roof, edge, upper, 0.218, 0.44);
        point(o, R::Trim, between(edge, upper, 0.064), upper, 0.238, 0.451);
        point(
            o,
            R::Cloth,
            between(edge, upper, 0.157),
            upper,
            0.244,
            0.453,
        );
        beam(
            o,
            R::Trim,
            at(0.149, waist[1], waist[2] - 0.035),
            at(0.21, edge[1], edge[2] + 0.024),
            0.032,
            0.04,
        );
    }
    oval(
        o,
        R::Wood,
        between(hip, neck, 0.046),
        between(hip, neck, 0.307),
        0.392,
        318.0 / 1000.0,
    );
    oval(
        o,
        R::Trim,
        between(hip, neck, 0.178),
        between(hip, neck, 0.289),
        0.409,
        0.332,
    );
    cloak(o, neck, k);
    hair(o, k);
}

fn cloak(o: &mut Parts, neck: Point, k: f32) {
    let mount = [0., neck[1] - 0.037, neck[2] - 0.094];
    let tip = [
        0.,
        mount[1] + 0.131 - 0.089 * k,
        mount[2] + 0.068 + 0.122 * k,
    ];
    let edge = [0., 0.469 + 0.392 * k, -0.409 - 0.389 * k];
    point(o, R::Roof, edge, tip, 0.755, 0.161);
    point(o, R::Trim, between(edge, tip, 0.028), tip, 0.76, 0.177);
    point(o, R::Cloth, between(edge, tip, 0.099), tip, 0.729, 0.19);
    // Gathered shoulder mantle and a two-tone folded hem.
    oval(
        o,
        R::Trim,
        [-0.264, mount[1] - 0.061, mount[2]],
        [0.264, mount[1] - 0.061, mount[2]],
        0.184,
        0.209,
    );
    oval(
        o,
        R::Cloth,
        [-0.269, mount[1] - 0.037, mount[2]],
        [0.269, mount[1] - 0.037, mount[2]],
        0.19,
        0.224,
    );
    for s in [-1., 1.] {
        let hem = [0.288 * s, edge[1] + 0.039, edge[2] - 0.024];
        let clasp = [0.157 * s, mount[1] + 0.011, mount[2] - 0.04];
        point(o, R::Trim, hem, clasp, 0.165, 0.099);
        point(o, R::Cloth, between(hem, clasp, 0.094), clasp, 0.174, 0.109);
        orb(o, R::Trim, clasp, [0.101, 0.102, 0.107]);
    }
    let lift = |t: f32, x: f32| {
        let [_, y, z] = between(edge, tip, t);
        [
            x,
            y + 0.115 * k * (1. - t),
            z - 0.115 * (1. - t) * (1. - 0.75 * k),
        ]
    };
    for s in [-1., 1.] {
        let side = lift(0.247, 0.081 * s);
        beam(o, R::Trim, lift(0.116, 0.), side, 0.024, 0.021);
        beam(o, R::Trim, lift(0.47, 0.), side, 0.024, 0.021);
    }
    orb(o, R::Roof, lift(0.26, 0.), [0.073, 0.086, 0.07]);
}

fn hair(o: &mut Parts, k: f32) {
    let h = 1.425 - 0.084 * k;
    let z = 0.313 * k;
    orb(o, R::Skin, [0., h - 0.02, z + 0.035], [0.373, 0.407, 0.344]);
    orb(o, R::Roof, [0., h + 0.08, z - 0.031], [0.44, 0.392, 0.431]);
    orb(
        o,
        R::Roof,
        [0., h - 0.018, z - 0.115],
        [0.384, 0.362, 0.262],
    );
    for s in [-1., 1.] {
        let temple = [0.141 * s, h + 0.127, z + 0.088];
        point(
            o,
            R::Roof,
            temple,
            [0.202 * s, h - 0.267, z + 0.142],
            0.139,
            0.165,
        );
        point(
            o,
            R::Accent,
            [0.174 * s, h + 0.123, z + 0.13],
            [0.214 * s, h - 0.139, z + 0.126],
            0.051,
            0.083,
        );
        point(
            o,
            R::Roof,
            [0.058 * s, h + 0.173, z + 0.109],
            [0.144 * s, h - 0.009, z + 0.209],
            0.14,
            0.167,
        );
        orb(
            o,
            R::Ink,
            [0.084 * s, h - 0.039, z + 0.183],
            [0.064, 0.09, 0.038],
        );
        orb(
            o,
            R::Accent,
            [0.086 * s, h - 0.054, z + 0.197],
            [0.039, 0.048, 0.019],
        );
        orb(
            o,
            R::Cloth,
            [0.092 * s, h - 0.02, z + 0.198],
            [0.021, 0.022, 0.021],
        );
        let ear = [0.175 * s, h - 0.014, z + 0.017];
        orb(o, R::Skin, ear, [0.067, 0.105, 0.072]);
        point(
            o,
            R::Trim,
            ear,
            [0.199 * s, h - 0.14, z + 0.022],
            0.055,
            0.061,
        );
    }
    let tie = [-0.084, h + 0.167, z - 0.182];
    // Bow, crest, long swept locks and a lighter ribbon glint.
    for sign in [-1., 1.] {
        point(
            o,
            R::Cloth,
            [tie[0] + sign * 0.132, h + 0.236, z - 0.227],
            tie,
            0.105,
            0.093,
        );
        point(
            o,
            R::Trim,
            tie,
            [tie[0] + sign * 0.136, h + 0.303, z - 0.2],
            0.062,
            0.065,
        );
    }
    for (dx, dy, d, role) in [
        (0., 0., 0.184, R::Roof),
        (-0.079, 0.054, 0.102, R::Accent),
        (0.067, -0.072, 0.125, R::Roof),
        (-0.113, -0.022, 0.059, R::Roof),
    ] {
        let crest = [-0.253 + dx, h + 0.214 + dy, z - 0.315 - 0.095 * k];
        let curl = [
            -0.363 + dx,
            h - 0.098 + dy + 0.18 * k,
            z - 0.457 - 0.389 * k,
        ];
        let whip = [
            -0.517 + dx,
            h - 0.251 + dy * 1.52 + 0.267 * k,
            z - 0.537 - 0.524 * k,
        ];
        let end = [
            -0.578 + dx * 1.49,
            h - 0.221 + dy * 2.85 + 0.283 * k,
            z - 0.565 - 0.69 * k,
        ];
        oval(
            o,
            role,
            between(tie, crest, -0.28),
            between(tie, crest, 1.35),
            d,
            d,
        );
        oval(
            o,
            role,
            between(crest, curl, -0.226),
            between(crest, curl, 1.28),
            d * 1.085,
            d,
        );
        oval(
            o,
            role,
            between(curl, whip, -0.55),
            between(curl, whip, 1.24),
            d * 0.843,
            d * 0.871,
        );
        point(
            o,
            role,
            between(curl, whip, 0.577),
            end,
            d * 0.724,
            d * 0.642,
        );
    }
    orb(o, R::Trim, tie, [0.17, 0.155, 0.16]);
    orb(
        o,
        R::Cloth,
        [tie[0] - 0.014, tie[1] + 0.01, tie[2] - 0.064],
        [0.091, 0.094, 0.069],
    );
}
