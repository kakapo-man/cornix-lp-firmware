# Cornix LP 非公式ファームウェア（Windows の Bluetooth 安定化版）

分割キーボード **Cornix LP** を Windows と Bluetooth で使うときに起きる、次の症状を減らすための非公式ファームウェアです。

- 入力が遅れる
- キーを1回押しただけなのに `rrrrrr` のように連続で入力される

[English](README.md)

> **現在の状態**: 1台の Cornix LP と Windows 11 の組み合わせで、以前より安定したことを体感で確認しています。送信出力を上げた版では、使い始めの調子は良好です。ただし長期間の確認はまだで、連続入力が完全に直ったとは言い切れません。メーカーの公式版ではないため、書き込みは自己責任でお願いします。

## 使い方

### 書き込む前に

**書き込むと、キー配置の変更と Bluetooth の登録がすべて消えます。** 次の3つを用意してください。

- Vial の `File → Save current layout` で保存したキー配置
- 元に戻すための[公式ファームウェア](https://github.com/jezailfunder/cornix-lp/tree/main)（左右の UF2）
- 作業中に使う別のキーボード

### 書き込み

左右の UF2 は[ビルド](#ビルド)して作ります。**必ず左右とも書き込んでください。**

1. 右手側を USB でつなぎ、リセットを素早く2回押します。表示されたドライブに `cornix-right.uf2` をコピーします。
2. 左手側も同じ手順で `cornix-left.uf2` をコピーします。
3. Windows の Bluetooth 設定から古い Cornix を削除し、ペアリングし直します。
4. [Vial](https://vial.rocks) で保存したキー配置を読み戻します。

公式版に戻すときも同じ手順です。

### Bluetooth の操作（初期配列）

| 操作 | キー |
| --- | --- |
| 接続先 1 / 2 / 3 に切り替え | `MO(2)` または `MO(3)` を押しながら、左端の列の上から2 / 3 / 4段目 |
| 今の接続先の登録を消す（Clear BT） | `MO(3)` を押しながら `B` |
| 左右の登録を消す（Clear Peer） | `MO(3)` を押しながら `Q` を5秒 |
| 左右の電池残量を LED で見る（Battery） | `MO(3)` を押しながら `T` |

登録済みの接続先に別の PC をつなぐときは、先に Clear BT を実行してください。Vial のロック解除は、左手側の最上段の両端（初期配列では `Tab` と `T`）です。

### 省電力に入るまでの時間を変える

左手側は、しばらくキー入力がないと左右間の通信をゆっくりにして電池を節約します。省電力中に打つと、最初の1打が少し遅れることがあります。省電力に入るまでの時間は、キーで切り替えられます。

| 操作 | キー |
| --- | --- |
| なし → 60分 → 120分 → なし…と順に切り替え（LR Sleep） | `MO(3)` を押しながら `W` |

切り替えると、左手側の左の LED が紫色で点滅し、回数で今の設定を知らせます（1回 = なし、2回 = 60分、3回 = 120分）。設定はキーボードに保存され、電源を切っても残ります。初期値は60分です。「なし」でも、PC がスリープしたときは省電力に入ります。

Vial では、キー一覧の「User」に `LR Sleep`（2行で「LR / Sleep」）として表示されるので、好きな場所に置けます。ファームウェアを書き換えると、保存した設定は初期値に戻ります。

### 電波の強さを変える

左右とも、電波の強さをキーで切り替えられます。強いほど途切れにくく、弱いほど電池が長持ちします。

| 操作 | キー |
| --- | --- |
| 0 → 2 → 4 → 6 → 8 dBm → 0 dBm…と順に切り替え（TX Power） | `MO(3)` を押しながら `E` |

切り替えると、左手側の左の LED が水色で点滅し、回数で今の設定を知らせます（1回 = 0 dBm、2回 = 2 dBm、3回 = 4 dBm、4回 = 6 dBm、5回 = 8 dBm）。左手側で切り替えた値は右手側にも送られます（右手側の LED は点滅しません）。左右がつながっていなかったときは、つながり直したときに届きます。設定は左右それぞれに保存され、電源を切っても残ります。初期値は 8 dBm です。

変わるのは、PC との接続と左右間の接続の電波です。PC や相手を探している間（つながる前）の電波は、いつも 8 dBm です。Vial では「User」に `TX Power` として表示されます。

### ディープスリープ（長く使わないと電源をほぼ切る）

決めた時間キー入力がないと、左右それぞれがほぼ電源オフの状態（ディープスリープ）になり、電池をほとんど使わなくなります。Bluetooth も切れます。

| 操作 | キー |
| --- | --- |
| なし → 2時間 → 4時間 → なし…と順に切り替え（Deep Sleep） | `MO(3)` を押しながら `R` |

- 切り替えると、左手側の左の LED が黄色で点滅し、回数で今の設定を知らせます（1回 = なし、2回 = 2時間、3回 = 4時間）。初期値は2時間です。設定は左右それぞれに保存され、電源を切っても残ります。
- 左手側が眠るときは、右手側にも知らせて一緒に眠らせます。右手側は、自分のキーが決めた時間押されなかったときにも眠ります。
- **起こすときは、左右それぞれのどれかのキーを1回押してください。** 押した側だけが目を覚まし、1〜3秒ほどで PC と左右にまたつながります。起こすために押したキーは入力されません。
- USB をつないでいる間は眠りません。

### 電池残量を確かめる（Battery キー）

`MO(3)` を押しながら `T` を押すと、左手側の LED で左右の電池残量を見られます。先に**左の LED が左手の残量**、少しあいだをあけて**右の LED が右手の残量**を点滅で表します。

| 点滅の回数 | 残量 |
| --- | --- |
| 1回 | 0〜20% |
| 2回 | 21〜40% |
| 3回 | 41〜60% |
| 4回 | 61〜80% |
| 5回 | 81〜100% |

色は、緑 = 61%以上、黄 = 21〜60%、赤 = 20%以下です。白で1回だけ光ったときは、残量がまだわかりません（右手とつながっていない、または電源を入れた直後）。Vial では User の中の `Battery` です。

### 右手の電池残量

右手も自分の電池残量を測り、左手を通して PC に知らせます。PC には電池が2つ（左手と、`Right` という名前の右手）あるように見えます。

- 右手の残量を PC に送るのは、残量が変わったときだけです。右手が送る量は増えず、左手もいつもの通信にのせて送るだけなので、電池の減りはほとんど変わりません。
- 2つめの電池を表示するかどうかは、PC 側しだいです。Windows の設定画面は1つ（左手）しか出さないことがあります。
- 右手の LED も、電池が少ないときの警告と満充電の表示をするようになります（今までは右手が残量を測っていなかったため、出ませんでした）。

### キーオーバーライド（修飾キーを押しているときだけ別のキーにする）

Vial の「Key Overrides」タブで、16件まで設定できます。たとえば Shift + `Backspace` で `Delete` を出すには、Enable にチェックし、Trigger に `Backspace`、Replacement に `Delete`、Trigger mods と Suppressed mods に `LShift` と `RShift` を選びます。設定はキーボードに保存されます。

RMK の Fork という仕組みに置きかえて動かしているため、次の点が Vial の説明と違います。

- Layers は効かず、どのレイヤーでも発動します。
- Trigger mods に種類の違う修飾キー（Ctrl と Shift など）を選ぶと、全部ではなく、どれか1つを押せば発動します。Shift だけ（左右どちらでも）のように1種類なら同じです。
- Options は効きません。元のキーを押した瞬間に、置きかえるかどうかを決めます。
- Enable のチェックを外すと、その1件は消えます。

### 困ったとき

| 症状 | 試すこと |
| --- | --- |
| ペアリングできない | Windows から Cornix を削除し、Clear BT を実行してからやり直す |
| PC の起動後、つながるのが遅い | どれかキーを押す。切断から5分たつと、キーを押すまで接続待ちを止めるため |
| Vial Web が Bluetooth で `Starting up...` のまま進まない | [Windows 11 での回避手順](#windows-11-で-vial-web-を開く)を試す。USB の場合は左手側をつなぐ |
| 入力が詰まる、途切れる | PC の Bluetooth アダプターを USB 延長ケーブルでキーボードの近くに置く（効果は未確認） |
| まだ連続入力が起きる | 左手側を USB でつなぎ、Windows の Bluetooth から Cornix を外して試す。右手のキーでまだ起きるなら左右間の通信、起きなくなれば PC との無線が疑わしい |

### Windows 11 で Vial Web を開く

書き換え前のファームウェアでも試せます。Cornix を Bluetooth で接続し、Vial を閉じてから、リポジトリのルートで以下を実行します。

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File ./tools/Start-VialBle.ps1
```

`Ready` が出たら、60秒以内に [Vial Web](https://vial.rocks/) を開き直し、`Start Vial` から接続します。スクリプトは Windows に一時的に低遅延の接続を要求し、終了時に要求を解除します。キー配置やペアリングは変更しません。

## 何をもとにしているか

| もとにしたもの | 使っている部分 |
| --- | --- |
| [numachang/cornix-rmk-custom](https://github.com/numachang/cornix-rmk-custom/tree/d5e7498bcd7f9c4861a26e587ad2d4e7842035be) | Cornix の配線、LED 表示、ビルド設定 |
| [RMK](https://github.com/rmk-rs/rmk/tree/00a42c35cc8b60e1b331c4c1226a906d9e81b6d4)（`00a42c35`） | キーボードの動作全般。`vendor/rmk/` にコピーして改造 |
| [公式ファームウェア](https://jezailfunder.com/pages/cornix-lp-firmware) | 初期のキー配置（10レイヤー） |
| [Microsoft UF2](https://github.com/microsoft/uf2/tree/70fdee51cf15a487526e88ada2d52346596f80af/utils) | UF2 への変換ツール |

## どこを、何のために変えたか

### 不安定になる理由（推定）

Cornix の左手側は、**1つの無線で「PC」と「右手側」の両方と通信**しています。従来はどちらも 7.5 ms 間隔で、しかも1回の通信ごとに 7.5 ms を予約する設定でした。2つの通信が時間を取り合うため、「キーを離した」という通知が遅れることがあります。この遅れが Windows のキーリピート開始より長くなると、連続入力になります。

同じ PC で安定していた別のキーボード（Jiffy 75）は、PC との通信が 15 ms 間隔でした。[Nordic の資料](https://github.com/nrfconnect/sdk-nrfxlib/blob/main/softdevice_controller/doc/scheduling.rst)も、2つの役割を同時に使う場合は予約時間を調整するよう勧めています。無線の衝突を直接測定したわけではありません。

その後の測定で、**PC に届く Cornix の電波がかなり弱い**ことも分かりました。同じ PC で、接続待ちの信号の強さ（中央値）を比べた結果です。0に近いほど強く届いています。

| キーボード | 強さ | 受信回数 |
| --- | --- | --- |
| Jiffy 75 | -68 dBm | 12 |
| Cornix（送信出力 +8 dBm） | -84 dBm | 7 |
| Cornix（元の 0 dBm） | 約 -92 dBm（計算値） | ― |

各1台、1回ずつの測定です。Cornix の電波が弱い理由と、左右間の電波の強さは分かっていません。

### 入力の遅れと連続入力への対策

| 変更 | 目的 | 場所 |
| --- | --- | --- |
| 1回の通信の予約時間を 7.5 → 2.5 ms | PC と右手側の通信が互いを妨げないようにする | `vendor/rmk/rmk-macro/src/codegen/chip/chip_init.rs` |
| PC との通信間隔を 7.5 → 15 ms | 右手側との通信に時間を空ける | `vendor/rmk/rmk/src/ble/mod.rs` |
| キーイベントの待ち行列を 16 → 64 件、同時発行数を 2 → 4 | 通信が詰まったときに「離した」通知が消えることや、左手側が止まることを防ぐ | `keyboard.toml` の `[event.keyboard]` |
| 左右の送信出力を 0 → +8 dBm（チップの上限）。キーで 0 / 2 / 4 / 6 / 8 dBm に切り替えられる | PC と左右間の電波を強くし、通信の途切れを減らす。左手側の電池の減りは少し早くなる見込み（未測定） | `keyboard.toml` の `default_tx_power`、`vendor/rmk/rmk/src/power_setting.rs` |
| チャタリング判定中もキーの走査を続ける（[RMK #1237](https://github.com/rmk-rs/rmk/pull/1237)） | ノイズをキー入力と誤認しないようにする | `vendor/rmk/rmk/src/matrix.rs` |

### 接続と設定の保存

| 変更 | 目的 | 場所 |
| --- | --- | --- |
| 接続待ちの信号を、最初の15秒だけ 200 → 50 ms 間隔 | PC が早く見つけられるようにする | `vendor/rmk/rmk/src/ble/mod.rs` |
| 登録済みの接続先を、別の PC で上書きしない | 意図しない登録の消失を防ぐ | `vendor/rmk/rmk/src/ble/profile.rs` |
| 通信速度の設定（1M）を、PC と左右間の両方に反映 | 2M への切り替えが失敗を繰り返す経路をなくす | `vendor/rmk/rmk/src/ble/mod.rs` |
| 内蔵クロックの誤差を 500 ppm と宣言（[RMK #1080](https://github.com/rmk-rs/rmk/pull/1080)） | 時計のずれで通信を取りこぼさないようにする | `chip_init.rs` |
| 中身の違う版を書き込んだら、保存済みの設定を初期化 | 古い設定が残って不具合が出るのを防ぐ | `vendor/rmk/rmk/build.rs`、`storage/mod.rs` |
| 1時間入力がなければ、左右間の通信を省電力にする。時間はキーで なし / 60分 / 120分 に切り替えられる | 電池の消費を減らす。会議などで少し手を離しただけでは省電力に入らず、すぐ打ち始められるようにする | `vendor/rmk/rmk/src/power_setting.rs`、`keyboard.toml` の `split_central_sleep_timeout_seconds`（初期値） |
| マウスホイールの上下を修正（[RMK #1384](https://github.com/rmk-rs/rmk/pull/1384)） | 逆方向にスクロールする不具合を直す | `vendor/rmk/rmk/src/keyboard/mouse.rs` |
| 決めた時間入力がなければディープスリープ（System OFF）に入り、キーで起きる。時間はキーで なし / 2時間 / 4時間 | 放置中の電池の消費をほぼなくす | `src/deep_sleep.rs`、`vendor/rmk/rmk/src/power_setting.rs` |
| 右手が見つからないとき、左手が受信しっぱなしで探すのは最初の30秒だけ。その後は 320 ms ごとに 40 ms だけ受信する | 右手が眠っている・電源が切れている間に、左手の電池が大きく減るのを防ぐ | `vendor/rmk/rmk/src/split/ble/central.rs` の `scan_peripherals` |
| 省電力中に左右の接続が切れてつながり直したら、省電力の通信間隔に戻す | つながり直したあと、次のキー入力まで速い通信のままになるのを防ぐ | 同 `sleep_manager_task` |
| 電池が少ないときの赤い点滅を約10秒で止める | 警告の LED 自体が、残り少ない電池を使い続けるのを防ぐ | `src/ws2812.rs` |
| 右手も電池残量を測り、左手が PC に2つめの電池（`Right`）として知らせる。残量が変わったときだけ送る | 右手の電池切れに前もって気づけるようにする | `keyboard.toml` の `[[split.peripheral]]`、`vendor/rmk/rmk/src/ble/battery_service.rs` |
| Vial のキーオーバーライドに対応（RMK の Fork として保存） | RMK では未実装で、Vial から設定できなかった | `vendor/rmk/rmk/src/host/via/vial.rs`、`keyboard.toml` の `fork_max_num` |

すべての差分は `git diff 522c745 -- vendor keyboard.toml src` で見られます。`522c745` は、もとのソースを取り込んだ時点のコミットです。

## ビルド

必要なもの: Rust（stable）、`thumbv7em-none-eabihf` ターゲット、`llvm-tools`、`flip-link`、libclang、Python 3。

Windows（動作確認済み）:

```powershell
./tools/Build-Uf2.ps1
```

`dist/` に `cornix-left.uf2` と `cornix-right.uf2` ができます。UF2 の書き込み範囲なども自動で検査します。[`cargo-make`](https://github.com/sagiegurari/cargo-make) を使う `cargo make uf2` も用意していますが、この版では確認していません。

Windows で `sdc_soc.h` が見つからないと出たら、Cargo が取得した `nrf-sdc` のフォルダーで次を実行します。

```bat
mklink /J nrf-sdc-sys\third_party nrf-mpsl-sys\third_party
```

## 設定を変える

多くの設定は `keyboard.toml` にあります。キー配置だけなら、ビルドせずに Vial で変更できます。

| 変えたいもの | 場所 |
| --- | --- |
| 初期のキー配置 | `keyboard.toml` の `[[layer]]` |
| 長押しの判定 | `keyboard.toml` の `[behavior.morse]` |
| 送信出力、通信速度 | `keyboard.toml` の `[ble]` |
| LED の明るさ、色、点灯時間 | `src/ws2812.rs` |

配線、`[storage]`、`memory.x` は基板に合わせた値です。変えると起動しなくなることがあります。

## Windows で切断を記録する

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File ./tools/Watch-Cornix.ps1
```

接続状態が変わった時刻を `logs/` に CSV で保存します。記録するのは接続状態だけで、入力内容は含みません。終了は `Ctrl+C` です。確認は2秒ごとなので、短い切断は記録されないことがあります。

## Windows で入力の遅れを測る

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File ./tools/Measure-KeyTiming.ps1
```

記録中に普段どおり打ち、`Ctrl+C` で止めます。キー入力が Windows に届いた時刻、左右、大まかな種類だけを `logs/` に保存し、どのキーを押したかは保存しません。Jiffy 75 も比較用に記録します。結果は次のコマンドで見ます。

```bash
python3 tools/analyze_key_timing.py logs/key-timing-日時.csv
```

Windows からは物理的に押した瞬間が見えないため、遅れは「押してから離すまでが20 ms未満」「文字キーが300 ms以上押されたまま」などの不自然な形から推定します。全体が常に同じだけ遅れる場合は検出できません。左右は QWERTY 配列を前提に判定します。

## Windows で電波の強さを比べる

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File ./tools/Measure-Signal.ps1
```

60秒の間に、左手側の電源を数回入れ直します。キーボードが信号を出すのは接続を待つ間だけなので、接続中は測れません。Jiffy 75 も同じ場所で測ると比べられます。分かるのはキーボードから PC に届く強さだけです。

## ライセンス

もとのプロジェクトと同じく、MIT または Apache-2.0 です。RMK のライセンスは `vendor/rmk/` にあります。
