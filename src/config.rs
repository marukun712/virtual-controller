use crate::gesture::Cond::{Any, Is};
use crate::gesture::Gesture::{Little, Peace, Point};
use crate::gesture::{Cond, Gesture};
use crate::osc;
use crate::osc::Input;

// 左手の条件, 右手の条件, OSC入力, 値
pub const BINDINGS: &[(Cond, Cond, Input, f32)] = &[
    (Is(Point), Any, osc::MOVE_FORWARD, 1.0), // 左手人差し指で前進
    (Is(Peace), Any, osc::MOVE_BACKWARD, 1.0), // 左手ピースで後退
    (Any, Is(Point), osc::LOOK_RIGHT, 1.0),   // 右手人差し指で右回転
    (Any, Is(Peace), osc::LOOK_LEFT, 1.0),    // 右手ピースで左回転
    (Any, Is(Little), osc::JUMP, 1.0),        // 右手小指でジャンプ
];

// 指が伸びていると判定する距離の比率
pub const EXTENDED_RATIO: f32 = 1.81;

// 移動のon/offを切り替える方法
#[allow(dead_code)]
pub enum ToggleMethod {
    Clap,             // 手を合わせる動作
    Gesture(Gesture), // 特定のジェスチャーをホールド
}
pub const TOGGLE_METHOD: ToggleMethod = ToggleMethod::Clap;

// 拍手の検出距離と、次の拍手を受け付けるために手を離す距離(メートル)
pub const CLAP_DISTANCE: f32 = 0.08;
pub const CLAP_RESET_DISTANCE: f32 = 0.15;

// ジェスチャーホールドの秒数
pub const TOGGLE_HOLD_SECONDS: f32 = 1.5;
