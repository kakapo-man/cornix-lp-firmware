# Cornix LP Windows Bluetooth 試作版

Cornix LP の新規ペアリングと、Windows のスリープ復帰後や切断後の再接続を評価するための非公式 RMK ファームウェアです。左右のビルドと UF2 の検査は済んでいます。実機に書き込んだ後の接続時間と切断頻度は未測定です。

## 試作版4での変更

- Windowsとの接続とペアリングには、試作版2と同じく、選択中のBT枠の登録情報だけを使います。
- 基板設定の `use_2m_phy = false` を、Windowsとの接続と左右間の接続の両方に反映します。以前は接続開始時に2 Mbpsへの切り替えを要求し、HCIエラー0x2Aで再試行を続ける経路がありました。この経路が実機の症状を引き起こしたかは未確認です。
- 試作版3のVial通信を引き継ぎます。暗号化された接続でVial要求を受けると低レイテンシを要求し、要求が2秒途切れると通常設定を要求します。
- 試作版2・3と同じ配列と保存形式です。更新後は以前使ったBT枠でWindowsに入力できるか、その後にVialの読み込みと、BT枠切り替え後の左右の入力を順に確認できます。試作版2の接続先切り替え処理を使うため、切り替え時に右側も一時的に再接続する症状は今回の実機確認項目です。

右側に試作版3が入っている場合、試作版4の右用UF2は試作版3と同じSHA-256なので、左側だけを更新できます。右側に試作版2が入っている場合は左右とも更新してください。ホスト側で関連テスト107件が通過し、Windowsとの実通信は実機確認待ちです。

## 試作版2で修正した点

- Vial設定とBluetoothペアリングは保存形式のバージョンで管理します。同じ保存形式の再ビルドでは引き継ぎます。配布した試作版1の保存形式は、既存の設定を保持したまま移行します。公式版や独自ビルドから切り替える場合に備え、Vialのバックアップを取ってください。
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

## 書き込みと復旧

1. 公式版のうち現在お使いのバージョンの左右UF2を手元に置き、Vialの `File → Save current layout` でキーマップを保存します。再ペアリングや書き込みで使える別の入力手段も用意します。
2. 各ハーフをUSB接続し、リセットを素早く2回押してUF2ドライブを出します。右には `cornix-right.uf2`、左には `cornix-left.uf2` を書き込みます。
3. 左右を起動します。試作版1から移行した場合は、Windowsでまず再接続を試します。新規ペアリングが必要な場合は古いWindows側の登録を削除し、キーボード側の同じ枠も `Clear BT` で消してからペアリングします。左右の入力、左右のノブ、Vialの順に確認します。
4. 戻す場合は、公式版の左右UF2を同じ要領で書き込み、再ペアリングして保存したキーマップを復元します。試作版1に戻す場合も、古いファームウェアが設定を初期化するため、事前にVialで保存してください。[公式更新手順](https://jezailfunder.com/ja/pages/cornix-lp-manual)・[公式UF2の配布元](https://github.com/jezailfunder/cornix-lp/tree/main)

ベースは [numachang/cornix-rmk-custom](https://github.com/numachang/cornix-rmk-custom/tree/d5e7498bcd7f9c4861a26e587ad2d4e7842035be) と [RMK 00a42c35](https://github.com/rmk-rs/rmk/tree/00a42c35cc8b60e1b331c4c1226a906d9e81b6d4) です。UF2変換ツールは [Microsoft UF2 70fdee5](https://github.com/microsoft/uf2/tree/70fdee51cf15a487526e88ada2d52346596f80af/utils) のものです。
