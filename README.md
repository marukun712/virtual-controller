# virtual-controller

OpenXR のハンドトラッキングで手の形を認識し、VRChat の OSC 入力としてコントローラ操作を送るツールです。
コントローラを持たずに、手の形だけで移動や回転、ジャンプができます。

## 必要なもの

- 次の拡張に対応した OpenXR ランタイム
  - `XR_EXT_hand_tracking`
  - `XR_MND_headless`
  - `XR_KHR_convert_timespec_time`
- ハンドトラッキングが使える HMD
- OSC を有効にした VRChat (同じ PC 上で動作していること)

OSC の送信先は `127.0.0.1:9000` 固定です。

## ビルドと実行

```
cargo build --release
./target/release/virtual-controller
```

Nix を使う場合は `nix develop` で開発環境に入れます。
`nix run .#build` で x86_64-unknown-linux-gnu 向けのリリースビルドを作成できます。

OpenXR ランタイムと VRChat を起動した状態で実行してください。

## 操作方法

認識できる手の形は、開いた手 (Open)、握った手 (Fist)、人差し指 (Point)、ピース (Peace)、小指 (Little)、
人差し指と小指 (RockNRoll) の 6 種類です。

初期設定のバインディングは次のとおりです。

| 手 | 手の形 | 動作 |
| --- | --- | --- |
| 左 | 人差し指 | 前進 |
| 左 | ピース | 後退 |
| 右 | 人差し指 | 右を向く |
| 右 | ピース | 左を向く |
| 右 | 小指 | ジャンプ |

## 有効と無効の切り替え

初期設定では拍手で入力の有効と無効を切り替えます。
両手の手のひらを 8cm 以内まで近づけると切り替わり、15cm 以上離すと次の拍手を受け付けます。
無効のあいだは、手の形が認識されても OSC は送信されません。

## 設定の変更

設定は `src/config.rs` にまとまっています。変更したら再ビルドしてください。

- `BINDINGS` : 左手の条件、右手の条件、OSC 入力、値の組み合わせ。
  条件は `Is(手の形)` で指定し、`Any` はその手の形を問いません。
  指定できる OSC 入力の一覧は `src/osc.rs` にあります。
- `TOGGLE_METHOD` : 有効と無効の切り替え方法。`ToggleMethod::Clap` が拍手、
  `ToggleMethod::Gesture(手の形)` が指定した手の形の長押しです。
- `CLAP_DISTANCE`, `CLAP_RESET_DISTANCE` : 拍手を検出する距離と、次の拍手を受け付けるために手を離す距離 (メートル)。
- `TOGGLE_HOLD_SECONDS` : 手の形の長押しで切り替える場合の秒数。
- `EXTENDED_RATIO` : 指が伸びていると判定する距離の比率。認識がうまくいかないときに調整します。

## ライセンス

MIT License
