use openxr as xr;
use std::net::UdpSocket;
use std::time::{Duration, Instant};
mod config;
mod gesture;
mod osc;

use gesture::Gesture;

struct Hands {
    left: Option<Gesture>,
    right: Option<Gesture>,
}

fn clap(left: Option<xr::Vector3f>, right: Option<xr::Vector3f>, armed: &mut bool) -> bool {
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

fn gesture_toggle(
    hands: &Hands,
    gesture: Gesture,
    start: &mut Option<Instant>,
    toggled: &mut bool,
    now: Instant,
) -> bool {
    if hands.left != Some(gesture) && hands.right != Some(gesture) {
        *start = None;
        *toggled = false;
    } else if let Some(start) = start {
        if !*toggled && now.duration_since(*start).as_secs_f32() >= config::TOGGLE_HOLD_SECONDS {
            *toggled = true;
            return true;
        }
    } else {
        *start = Some(now);
    }
    false
}

fn apply(sock: &UdpSocket, hands: &Hands, was: &Hands) -> anyhow::Result<()> {
    for (l, r, input, v) in config::BINDINGS {
        let held = l.matches(hands.left) && r.matches(hands.right);
        let was_held = l.matches(was.left) && r.matches(was.right);
        if held {
            osc::send_input(sock, *input, *v)?;
        } else if was_held {
            osc::send_input(sock, *input, 0.0)?;
        }
    }
    Ok(())
}

fn now(instance: &xr::Instance) -> anyhow::Result<xr::Time> {
    let ext = instance
        .exts()
        .khr_convert_timespec_time
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("XR_KHR_convert_timespec_time unsupported"))?;

    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) };

    let mut t = xr::Time::from_nanos(0);
    let r = unsafe {
        (ext.convert_timespec_time_to_time)(instance.as_raw(), &ts as *const _ as *const _, &mut t)
    };
    if r != xr::sys::Result::SUCCESS {
        return Err(r.into());
    }
    Ok(t)
}

fn main() -> anyhow::Result<()> {
    let entry = unsafe { xr::Entry::load(&())? };

    let mut exts = xr::ExtensionSet::default();
    exts.ext_hand_tracking = true;
    exts.mnd_headless = true;
    exts.khr_convert_timespec_time = true;

    let instance = entry.create_instance(
        &xr::ApplicationInfo {
            application_name: "virtual-controller",
            application_version: 1,
            engine_name: "",
            engine_version: 0,
            ..Default::default()
        },
        &exts,
        &[],
        &(),
    )?;

    let system = instance.system(xr::FormFactor::HEAD_MOUNTED_DISPLAY)?;

    let (session, _waiter, _stream) = unsafe {
        instance.create_session::<xr::Headless>(system, &xr::headless::SessionCreateInfo {})?
    };

    let space =
        session.create_reference_space(xr::ReferenceSpaceType::LOCAL, xr::Posef::IDENTITY)?;

    let right = session.create_hand_tracker(xr::Hand::RIGHT)?;
    let left = session.create_hand_tracker(xr::Hand::LEFT)?;

    let mut buf = xr::EventDataBuffer::new();
    let mut running = false;

    let sock = UdpSocket::bind("127.0.0.1:0")?;
    let mut was = Hands {
        left: None,
        right: None,
    };
    let mut clap_armed = false;
    let mut hold_start = None;
    let mut toggled = false;
    let mut enabled = true;

    loop {
        while let Some(ev) = instance.poll_event(&mut buf)? {
            if let xr::Event::SessionStateChanged(e) = ev {
                match e.state() {
                    xr::SessionState::READY => {
                        session.begin(xr::ViewConfigurationType::PRIMARY_STEREO)?;
                        running = true;
                    }
                    xr::SessionState::STOPPING => {
                        session.end()?;
                        running = false;
                    }
                    xr::SessionState::EXITING | xr::SessionState::LOSS_PENDING => {
                        return Ok(());
                    }
                    _ => {}
                }
            }
        }

        if !running {
            std::thread::sleep(Duration::from_millis(100));
            continue;
        }

        let t = now(&instance)?;

        let left_joints = space.locate_hand_joints(&left, t)?;
        let right_joints = space.locate_hand_joints(&right, t)?;
        let detected = Hands {
            left: left_joints
                .as_ref()
                .and_then(|j| gesture::detect(j, config::EXTENDED_RATIO)),
            right: right_joints
                .as_ref()
                .and_then(|j| gesture::detect(j, config::EXTENDED_RATIO)),
        };

        let toggle = match config::TOGGLE_METHOD {
            config::ToggleMethod::Clap => {
                let palm = |j: &xr::HandJointLocations| {
                    j[xr::HandJoint::PALM.into_raw() as usize].pose.position
                };
                clap(
                    left_joints.as_ref().map(palm),
                    right_joints.as_ref().map(palm),
                    &mut clap_armed,
                )
            }
            config::ToggleMethod::Gesture(gesture) => gesture_toggle(
                &detected,
                gesture,
                &mut hold_start,
                &mut toggled,
                Instant::now(),
            ),
        };
        if toggle {
            enabled = !enabled;
            println!("enabled: {}", enabled);
        }

        let hands = if enabled {
            detected
        } else {
            Hands {
                left: None,
                right: None,
            }
        };

        apply(&sock, &hands, &was)?;
        was = hands;

        std::thread::sleep(Duration::from_millis(11));
    }
}
