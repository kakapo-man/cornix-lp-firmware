# Cornix LP Windows Bluetooth 試作版

Cornix LP の新規ペアリングと、Windows のスリープ復帰後や切断後の再接続を評価するための非公式 RMK ファームウェアです。左右のビルドと UF2 の検査は済んでいます。実機に書き込んだ後の接続時間と切断頻度は未測定です。

## 保存領域の初期化（最新の変更）

- **中身の違うファームを書き込むと、最初の起動で保存領域を初期化します。** キー配置と挙動設定は `keyboard.toml` の初期値に戻り、Bluetooth の登録はすべて消えます。書き込み後は、Windows 側の Cornix の登録を削除してペアリングし直してください。Vial で変えた配列は、書き込み前に `File → Save current layout` で保存し、書き込み後に読み戻します。
- 判定には、ファームのソースと設定ファイル（`keyboard.toml`・`vial.json`・`src/`・`vendor/rmk/`・`Cargo.lock` など）の内容から作るハッシュを使います（`vendor/rmk/rmk/build.rs`）。同じ UF2 を書き直した場合は設定が残ります。時刻は使わないため、同じソースからは同じ UF2 ができます。
- 以前の版（試作版2〜4）は保存形式が同じなら設定を引き継いでいましたが、古い配列や登録が残って BT 枠の切り替えなどが効かなくなる問題があったため、この方式に変えました。

## 試作版4での変更

- Windowsとの接続とペアリングには、試作版2と同じく、選択中のBT枠の登録情報だけを使います。
- 基板設定の `use_2m_phy = false` を、Windowsとの接続と左右間の接続の両方に反映します。以前は接続開始時に2 Mbpsへの切り替えを要求し、HCIエラー0x2Aで再試行を続ける経路がありました。この経路が実機の症状を引き起こしたかは未確認です。
- 試作版3のVial通信を引き継ぎます。暗号化された接続でVial要求を受けると低レイテンシを要求し、要求が2秒途切れると通常設定を要求します。
- 試作版2・3と同じ配列と保存形式です。更新後は以前使ったBT枠でWindowsに入力できるか、その後にVialの読み込みと、BT枠切り替え後の左右の入力を順に確認できます。試作版2の接続先切り替え処理を使うため、切り替え時に右側も一時的に再接続する症状は今回の実機確認項目です。

右側に試作版3が入っている場合、試作版4の右用UF2は試作版3と同じSHA-256なので、左側だけを更新できます。右側に試作版2が入っている場合は左右とも更新してください。ホスト側で関連テスト107件が通過し、Windowsとの実通信は実機確認待ちです。

## 試作版2で修正した点

- （最新版では廃止）Vial設定とBluetoothペアリングは保存形式のバージョンで管理し、同じ保存形式の再ビルドでは引き継いでいました。配布した試作版1の保存形式は、既存の設定を保持したまま移行していました。公式版や独自ビルドから切り替える場合に備え、Vialのバックアップを取ってください。
- 登録済みBluetooth枠では登録済みの端末と再接続します。別の端末に切り替えるときやWindows側から登録を削除したときは、同じ枠で `Clear BT` を実行してからペアリングし直します。
- 左ハーフの `MO(3)` を押しながら `B` を押して離すと、現在の枠で `Clear BT` が働きます。左右をつないだ状態で `MO(3)` を押したまま `Q` を5秒押し続けると、`Clear Peer` が働きます。試作版1から移行した配列や保存済み配列でこれらのキーを使う場合は、Vialの `User` タブで割り当ててください。
- 通常ビルドは `keyboard.toml` を使います。設定消去用のビルドは `cargo make uf2-reset` で別の設定とファイル名を使います。

## 変更点

- PCがキーボードを見つけやすくするため、Bluetoothの広告間隔を、検索開始から最初の15秒は50 ms、その後は従来と同じ200 msにしました。広告を続ける時間は合計5分です。
- nRF52840の低周波クロックの精度を500 ppmと宣言するRMK本家の修正を取り込みました。時計のばらつきを考慮して通信相手が受信を待てるようになります。[RMK #1080](https://github.com/rmk-rs/rmk/pull/1080)
- マウスホイールの上下方向が逆になるRMKの不具合を修正しました。[RMK #1384](https://github.com/rmk-rs/rmk/pull/1384)
- Vial対応のまま、公式配布の10レイヤーをベースに復旧キーを追加しました。個別の `.vil` バックアップ、特に Combo、Tap Dance、Macro の読み戻しは実機で確認が必要です。[公式の初期キーマップ](https://jezailfunder.com/pages/cornix-lp-firmware)

## 設定・ビルド・検査

| 確認したいもの | ファイル |
| --- | --- |
| キーマップ、左右の配線、Bluetooth 1M PHY、保存領域、Vialの解除キー | `keyboard.toml` |
| Bluetoothの広告間隔とタイムアウト | `vendor/rmk/rmk/src/ble/mod.rs` |
| 低周波クロックの設定 | `vendor/rmk/rmk-macro/src/codegen/chip/chip_init.rs` |
| アプリと設定領域の境界 | `memory.x` と `tools/verify_uf2.py` |

```powershell
git log --oneline
git show cornix-win-ble-preview-2:keyboard.toml
./tools/Build-Uf2.ps1
```

ビルドは共通の `Cargo.lock` を使い、`dist/` に左右のUF2を生成します。このPCでは、Git管理外の `local/Build-Environment.ps1` がワークスペース内のツールチェーンを読み込みます。別の環境でビルドする場合は Rust stable、`thumbv7em-none-eabihf`、`llvm-tools`、`flip-link`、libclang、Python 3 が必要です。今回のコンパイラーは Rust 1.100.1 です。保存領域の移行・再起動・消去を含むストレージ関連8件、マウス関連55件、BLE関連3件のユニットテストが通過しました。通常設定の読み込みと、明示的に指定した消去用設定の読み込みは別々に検証しました。

UF2の検査ではnRF52840用の識別子、ブロックの連続性、起動ベクター、リンク済みバイナリーとの一致を確認します。左・右ともアプリ先頭は `0x1000` です。ビルドにはDFU機能を組み込んでいません。UF2の書き込み範囲は設定領域の先頭 `0xA0000` より手前に収まります。Vialのロック解除には、左ハーフの上段の両端（初期配列では Tab と T）の2キーを使います。

## Windowsで接続の変化を記録する

```powershell
powershell.exe -NoProfile -File ./tools/Watch-Cornix.ps1
```

終了は `Ctrl+C` です。ログは `logs/` にCSVで保存されます。2秒ごとにWindowsから見た接続状態を確認し、状態が変わった時刻と Bluetooth ドライバーがアンロードされた時刻（BTHUSB 17）を記録します。記録項目は時刻・情報源・状態です。2秒未満の切断は記録から漏れる場合があります。`-DurationSeconds 60` を付けると1分で止まります。

このPCの調査では、7日間に見つかったBTHUSB 17の9件すべてがスリープ復帰の前後1秒以内に発生していました。公式版と試作版の両方で、初回ペアリングとスリープ復帰を同じ条件で3回ずつ試し、キーが入力できるまでの秒数とCSVを比べてください。

## コードの読み方（どこを変えると何が起きるか）

普段触るのはほぼ `keyboard.toml` だけです。Rust のコードは薄く、キーボードの動作の大半は RMK ライブラリが担います。

```
keyboard.toml  ──(RMKのマクロが読む)──▶ 自動生成されるRustコード ─┐
src/central.rs     … 左手(USB親機)のエントリ                      ├─▶ ビルド → .uf2
src/peripheral.rs  … 右手のエントリ                                │
src/ws2812.rs      … LED表示ロジック(唯一の自作ロジック)          │
vendor/rmk/        … RMK本体のコピー+Bluetooth改造 ────────────────┘
```

### `keyboard.toml`

| 変更箇所 | 起きること |
|---|---|
| `[[layer]]` の `keys` | キー配列が変わる。`MO(1)` は押している間レイヤー1、`User0` などは Vial 側のカスタムキー用 |
| `[behavior.morse]` | タップ/ホールドの挙動。`hold_timeout` は単独で押し続けたときにホールド扱いになるまでの時間。`permissive_hold` と `enable_flow_tap` はロールオーバー時の誤ホールドを防ぐ |
| `[ble]` | 送信出力、PHY、バッテリー ADC の分圧比。`use_2m_phy = false` は 1M PHY |
| `[storage]` | 設定保存先のフラッシュ領域（`0xA0000` から 128KiB）。ブートローダーや本体と重なる値にすると壊れるため変更しない |
| `[host]` `unlock_keys` | Vial のロック解除に使う 2 キー |
| `[split.*]` のピン、`matrix_map` | 配線と物理配置。基板固有なので原則触らない |
| `[rmk]` | コンボ、モース、BLE プロファイルの最大数 |

`build.rs` が `keyboard.toml` の変更を検知して再コンパイルさせるため、編集が反映されないことはありません。

### `src/central.rs` と `src/peripheral.rs`

- `#[rmk_central]` / `#[rmk_peripheral]` マクロが、BLE・マトリクス・エンコーダー・分割通信のコードを `keyboard.toml` から生成します。
- 自分で書いているのは LED 用の PWM ピン割り当てだけです。左は `P0_24` がデータ線・`P0_13` が LED 電源、右はその逆です（基板配線の違い）。
- ピン番号を変えると LED が点かなくなります。それ以外への影響はありません。

### `src/ws2812.rs`

各ハーフの WS2812 LED 2 個の表示を担当します。内側(pixel 0)はバッテリー・充電・相手ハーフとの接続切れ、外側(pixel 1)は BT プロファイルと接続状態です。

- 定数で見た目を調整できます。`LEVEL` / `BREATH_PEAK` は明るさ、`BATTERY_LOW` は低電圧警告のしきい値（20%）、`*_SHOW_FRAMES` は点灯時間（1フレーム約33ms）、`BLINK_*` は点滅速度です。
- `inner_color()` / `outer_color()` が「状態 → 色」を決めます。色や条件を変えたいときはここを編集します。
- `on_*_event` 系は RMK から届くイベントを保存するだけで、表示は `poll` が約33msごとに行います。
- `PWM_TOP` / `W0` / `W1` は WS2812 の信号タイミングそのものなので変えないでください。LED が光らなくなります。

### `vendor/rmk/`

上流 RMK のコピーに Bluetooth 改造（ペアリング情報の保持、ファームが変わったときの保存領域の初期化、再接続の改善）を加えたものです。主な変更先は `ble/mod.rs`、`ble/profile.rs`、`storage/mod.rs` です。理解せずに触ると、ペアリングが消えたり再接続が不安定になったりします。

### ビルド関連

- `Cargo.toml`: 依存の定義。`nrf-sdc` / `nrf-mpsl` の `rev` は RMK の BLE スタックと揃える必要があるため変えない。
- `memory.x`: フラッシュ/RAM の配置。ブートローダーとの境界を決めるため触らない。
- `Makefile.toml` / `tools/`: `cargo make uf2` で `dist/` に左右の UF2 を生成し、`verify_uf2.py` で検査する。
- `.cargo/config.toml`: `DEFMT_LOG = "error"` でログを抑えている。増やすと高速打鍵時に遅延が出る恐れがある。

### やりたいこと別の早見表

| やりたいこと | 触る場所 | 難易度 |
|---|---|---|
| キー配置を変える | Vial、または `keyboard.toml` の `[[layer]]` | 易 |
| タップ/ホールドの感度 | `keyboard.toml` の `[behavior.morse]` | 易 |
| LED の明るさ・点灯時間 | `ws2812.rs` 冒頭の定数 | 易 |
| LED の色・条件 | `ws2812.rs` の `inner_color` / `outer_color` | 中 |
| BLE 出力・PHY | `keyboard.toml` の `[ble]`（実機で再接続を確認） | 易 |
| 再接続・ペアリングの挙動 | `vendor/rmk/rmk/src/ble/` | 難 |
| ピン・配線 | `keyboard.toml` と `central.rs` / `peripheral.rs` | 非推奨 |

### 変更時の注意

1. まず `keyboard.toml` と `ws2812.rs` の定数だけを触る。
2. 書き込む前に公式 UF2 と Vial のキーマップを保存しておく。
3. 左（central）と右（peripheral）は別バイナリ。`keyboard.toml` を変えたら両方書き込む。片方だけだと設定が食い違う。

## 書き込みと復旧

1. 公式版のうち現在お使いのバージョンの左右UF2を手元に置き、Vialの `File → Save current layout` でキーマップを保存します。再ペアリングや書き込みで使える別の入力手段も用意します。
2. 各ハーフをUSB接続し、リセットを素早く2回押してUF2ドライブを出します。右には `cornix-right.uf2`、左には `cornix-left.uf2` を書き込みます。
3. 左右を起動します。試作版1から移行した場合は、Windowsでまず再接続を試します。新規ペアリングが必要な場合は古いWindows側の登録を削除し、キーボード側の同じ枠も `Clear BT` で消してからペアリングします。左右の入力、左右のノブ、Vialの順に確認します。
4. 戻す場合は、公式版の左右UF2を同じ要領で書き込み、再ペアリングして保存したキーマップを復元します。試作版1に戻す場合も、古いファームウェアが設定を初期化するため、事前にVialで保存してください。[公式更新手順](https://jezailfunder.com/ja/pages/cornix-lp-manual)・[公式UF2の配布元](https://github.com/jezailfunder/cornix-lp/tree/main)

ベースは [numachang/cornix-rmk-custom](https://github.com/numachang/cornix-rmk-custom/tree/d5e7498bcd7f9c4861a26e587ad2d4e7842035be) と [RMK 00a42c35](https://github.com/rmk-rs/rmk/tree/00a42c35cc8b60e1b331c4c1226a906d9e81b6d4) です。UF2変換ツールは [Microsoft UF2 70fdee5](https://github.com/microsoft/uf2/tree/70fdee51cf15a487526e88ada2d52346596f80af/utils) のものです。
