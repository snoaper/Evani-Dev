//! Surveyed river sections shared by terrain, bank planting, collision,
//! whitewater and optical passes. The path callback returns centre and
//! half width in a frame with X across and Z along the channel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Channel {
    pub level: f32,
    pub start: f32,
    pub end: f32,
    pub spacing: f32,
    pub margin: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Section {
    pub z: f32,
    pub centre: f32,
    pub span: f32,
    pub tangent: [f32; 2],
    pub distance: f32,
}
#[derive(Clone, Debug)]
pub struct Survey {
    pub profile: Channel,
    pub rows: Vec<Section>,
    pub depth: Vec<f32>,
}
pub const ACROSS: usize = 49;
impl Channel {
    /// Depth is measured against the actual triangulated ground. Section
    /// direction follows the bends; distance is accumulated along the flow.
    pub fn survey(
        self,
        axis: impl Fn(f32) -> (f32, f32),
        bed: impl Fn(f32, f32) -> f32,
    ) -> Result<Survey, String> {
        if !self.level.is_finite()
            || !self.margin.is_finite()
            || self.margin < 0.
            || !self.spacing.is_finite()
            || self.spacing <= 0.
            || self.end <= self.start
            || !self.start.is_finite()
            || !self.end.is_finite()
        {
            return Err("invalid river limits".into());
        }
        let n = ((self.end - self.start) / self.spacing).ceil();
        if n > 4096. {
            return Err("river needs a second survey interval".into());
        }
        let mut rows: Vec<Section> = Vec::with_capacity(n as usize + 1);
        let mut depth = Vec::with_capacity(rows.capacity() * ACROSS);
        for i in 0..=n as usize {
            let z = self.start + self.spacing * i as f32;
            let (centre, width) = axis(z);
            if !centre.is_finite() || !width.is_finite() || width <= 0. {
                return Err("non-positive river width".into());
            }
            let span = width + self.margin;
            let dx = axis(z + self.spacing).0 - axis(z - self.spacing).0;
            let dz = self.spacing * 2.;
            let norm = dx.hypot(dz);
            let tangent = [dx / norm, dz / norm];
            let distance = rows
                .last()
                .map_or(0., |p| p.distance + (centre - p.centre).hypot(z - p.z));
            for j in 0..ACROSS {
                let x = centre + span * (j as f32 * 2. / (ACROSS - 1) as f32 - 1.);
                let y = bed(x, z);
                if !y.is_finite() {
                    return Err("riverbed must be finite".into());
                }
                depth.push(self.level - y);
            }
            rows.push(Section {
                z,
                centre,
                span,
                tangent,
                distance,
            });
        }
        Ok(Survey {
            profile: self,
            rows,
            depth,
        })
    }
}
impl Survey {
    pub fn depth_at(&self, x: f32, z: f32) -> Option<f32> {
        if !(self.profile.start..=self.profile.end).contains(&z) {
            return None;
        }
        let h = (z - self.profile.start) / self.profile.spacing;
        let i = (h.floor() as usize).min(self.rows.len() - 2);
        let sample = |i: usize| {
            let row = self.rows[i];
            let s = ((x - row.centre) / row.span * 0.5 + 0.5) * (ACROSS - 1) as f32;
            if !(0. ..=(ACROSS - 1) as f32).contains(&s) {
                return None;
            }
            let j = (s as usize).min(ACROSS - 2);
            let left = self.depth[i * ACROSS + j];
            let right = self.depth[i * ACROSS + j + 1];
            Some(left + (right - left) * (s - j as f32))
        };
        let a = sample(i)?;
        Some(a + (sample(i + 1)? - a) * (h - i as f32))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bends_follow_the_channel_and_signed_depth_resolves_the_shore() {
        let c = Channel {
            level: 0.04,
            start: 0.,
            end: 10.,
            spacing: 0.25,
            margin: 1.,
        };
        let s = c
            .survey(|z| (z * 0.5, 2.), |x, z| 0.04 + (x - z * 0.5).abs() - 2.)
            .unwrap();
        assert_eq!(s.rows.len(), 41);
        assert!(s.rows[40].distance > 11.1);
        assert!(s.rows[7].tangent[0] > 0.44);
        assert!((s.depth_at(1., 2.).unwrap() - 2.).abs() < 1e-5);
        assert!(s.depth_at(3.1, 2.).unwrap() < 0.);
        assert!(s.depth_at(4.5, 2.).is_none());
        assert!(c.survey(|_| (0., 0.), |_, _| 1.).is_err());
    }
}
