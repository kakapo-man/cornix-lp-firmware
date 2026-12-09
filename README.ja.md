# Cornix LP Windows Bluetooth 試作版

Cornix LP の新規ペアリングと、Windows のスリープ復帰後や切断後の再接続を評価するための非公式 RMK ファームウェアです。左右のビルドと UF2 の検査は済んでいます。実機に書き込んだ後の接続時間と切断頻度は未測定です。

## 変更点

- PCがキーボードを見つけやすくするため、Bluetoothの広告間隔を、検索開始から最初の15秒は50 ms、その後は従来と同じ200 msにしました。広告を続ける時間は合計5分です。
- nRF52840の低周波クロックの精度を500 ppmと宣言するRMK本家の修正を取り込みました。時計のばらつきを考慮して通信相手が受信を待てるようになります。[RMK #1080](https://github.com/rmk-rs/rmk/pull/1080)
- マウスホイールの上下方向が逆になるRMKの不具合を修正しました。[RMK #1384](https://github.com/rmk-rs/rmk/pull/1384)
- Vial対応のまま、公式配布の初期キーマップ10レイヤーを組み込みました。個別の `.vil` バックアップ、特に Combo、Tap Dance、Macro の読み戻しは実機で確認が必要です。[公式の初期キーマップ](https://jezailfunder.com/pages/cornix-lp-firmware)

## 設定・ビルド・検査

| 確認したいもの | ファイル |
| --- | --- |
| キーマップ、左右の配線、Bluetooth 1M PHY、保存領域、Vialの解除キー | `keyboard.toml` |
| Bluetoothの広告間隔とタイムアウト | `vendor/rmk/rmk/src/ble/mod.rs` |
| 低周波クロックの設定 | `vendor/rmk/rmk-macro/src/codegen/chip/chip_init.rs` |
| アプリと設定領域の境界 | `memory.x` と `tools/verify_uf2.py` |

```powershell
git log --oneline
git show cornix-win-ble-preview-1:keyboard.toml
./tools/Build-Uf2.ps1
```

ビルドは共通の `Cargo.lock` を使い、`dist/` に左右のUF2を生成します。このPCでは、Git管理外の `local/Build-Environment.ps1` がワークスペース内のツールチェーンを読み込みます。別の環境でビルドする場合は Rust stable、`thumbv7em-none-eabihf`、`llvm-tools`、`flip-link`、libclang、Python 3 が必要です。今回のコンパイラーは Rust 1.100.1 です。再生成した初期キーマップは保存済みの設定とバイト単位で一致し、RMKのマウス関連ユニットテスト55件が通過しました。

UF2の検査ではnRF52840用の識別子、ブロックの連続性、起動ベクター、リンク済みバイナリーとの一致を確認します。左・右ともアプリ先頭は `0x1000` です。ビルドにはDFU機能を組み込んでいません。UF2の書き込み範囲は設定領域の先頭 `0xA0000` より手前に収まります。Vialのロック解除には、左ハーフの上段の両端（初期配列では Tab と T）の2キーを使います。

## Windowsで接続の変化を記録する

```powershell
powershell.exe -NoProfile -File ./tools/Watch-Cornix.ps1
```

終了は `Ctrl+C` です。ログは `logs/` にCSVで保存されます。2秒ごとにWindowsから見た接続状態を確認し、状態が変わった時刻と Bluetooth ドライバーがアンロードされた時刻（BTHUSB 17）を記録します。記録項目は時刻・情報源・状態です。2秒未満の切断は記録から漏れる場合があります。`-DurationSeconds 60` を付けると1分で止まります。

このPCの調査では、7日間に見つかったBTHUSB 17の9件すべてがスリープ復帰の前後1秒以内に発生していました。公式版と試作版の両方で、初回ペアリングとスリープ復帰を同じ条件で3回ずつ試し、キーが入力できるまでの秒数とCSVを比べてください。

## 書き込みと復旧

1. 公式版のうち現在お使いのバージョンの左右UF2を手元に置き、Vialの `File → Save current layout` でキーマップを保存します。再ペアリングや書き込みで使える別の入力手段も用意します。
2. WindowsのBluetooth設定から既存のCornixを削除します。各ハーフをUSB接続し、リセットを素早く2回押してUF2ドライブを出します。
3. 右には `cornix-right.uf2`、左には `cornix-left.uf2` を書き込みます。左右を起動し、WindowsでCornixをペアリングします。左右の入力、左右のノブ、Vialの順に確認します。
4. 戻す場合は、公式版の左右UF2を同じ要領で書き込み、再ペアリングして保存したキーマップを復元します。[公式更新手順](https://jezailfunder.com/ja/pages/cornix-lp-manual)・[公式UF2の配布元](https://github.com/jezailfunder/cornix-lp/tree/main)

ベースは [numachang/cornix-rmk-custom](https://github.com/numachang/cornix-rmk-custom/tree/d5e7498bcd7f9c4861a26e587ad2d4e7842035be) と [RMK 00a42c35](https://github.com/rmk-rs/rmk/tree/00a42c35cc8b60e1b331c4c1226a906d9e81b6d4) です。UF2変換ツールは [Microsoft UF2 70fdee5](https://github.com/microsoft/uf2/tree/70fdee51cf15a487526e88ada2d52346596f80af/utils) のものです。
