use openxr as xr;

#[derive(Clone, Copy, PartialEq)]
pub enum Gesture {
    Open,
    Fist,
    Point,
    Peace,
    Little,
    RockNRoll,
}

// マップの条件。Any はその手の形を問わない
#[derive(Clone, Copy)]
pub enum Cond {
    Any,
    Is(Gesture),
}

impl Cond {
    pub fn matches(&self, gesture: Option<Gesture>) -> bool {
        match self {
            Cond::Any => true,
            Cond::Is(g) => gesture == Some(*g),
        }
    }
}

// 2点間の距離
pub fn dist(a: xr::Vector3f, b: xr::Vector3f) -> f32 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
}

// 指が伸びているかの判定
fn extended(
    j: &xr::HandJointLocations,
    prox: xr::HandJoint,
    tip: xr::HandJoint,
    ratio: f32,
) -> bool {
    let p = |h: xr::HandJoint| j[h.into_raw() as usize].pose.position;
    let w = p(xr::HandJoint::WRIST);
    dist(w, p(tip)) / dist(w, p(prox)) > ratio
}

// 人差し指、中指、薬指、小指が伸びているかをそれぞれ判定して、ポーズを割当
pub fn detect(j: &xr::HandJointLocations, ratio: f32) -> Option<Gesture> {
    use xr::HandJoint as H;
    let index = extended(j, H::INDEX_PROXIMAL, H::INDEX_TIP, ratio);
    let middle = extended(j, H::MIDDLE_PROXIMAL, H::MIDDLE_TIP, ratio);
    let ring = extended(j, H::RING_PROXIMAL, H::RING_TIP, ratio);
    let little = extended(j, H::LITTLE_PROXIMAL, H::LITTLE_TIP, ratio);

    match (index, middle, ring, little) {
        (true, true, true, true) => Some(Gesture::Open),
        (false, false, false, false) => Some(Gesture::Fist),
        (true, false, false, false) => Some(Gesture::Point),
        (true, true, false, false) => Some(Gesture::Peace),
        (false, false, false, true) => Some(Gesture::Little),
        (true, false, false, true) => Some(Gesture::RockNRoll),
        _ => None,
    }
}
