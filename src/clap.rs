use openxr as xr;

use crate::{config, gesture};

pub fn detect_clap(
    left: Option<xr::Vector3f>,
    right: Option<xr::Vector3f>,
    armed: &mut bool,
) -> bool {
    match (left, right) {
        (Some(left), Some(right)) => {
            let distance = gesture::dist(left, right);
            if distance >= config::CLAP_RESET_DISTANCE {
                *armed = true;
            } else if distance <= config::CLAP_DISTANCE && *armed {
                *armed = false;
                return true;
            }
        }
        _ => *armed = false,
    }
    false
}
