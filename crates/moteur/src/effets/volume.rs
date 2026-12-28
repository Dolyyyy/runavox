//! Plus fort ou moins fort.
use super::Effet;
use crate::genres::reglages;

pub(super) struct Volume(reglages::Volume);

impl Effet for Volume {
    type Reglages = reglages::Volume;

    fn new(reglages: &reglages::Volume) -> Self {
        Self(*reglages)
    }

    fn regler(&mut self, reglages: &reglages::Volume) {
        self.0 = *reglages;
    }

    fn traiter(&mut self, bloc: &mut [f32]) {
        let gain = self.0.volume.gain();
        for x in bloc {
            *x *= gain;
        }
    }
}
