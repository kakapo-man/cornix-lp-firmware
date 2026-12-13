# Cornix LP ZMK 版

RMK 版（`main` ブランチ）で残った入力の詰まりを、別の無線制御を使う ZMK で試すためのブランチです。**実機では未確認です。**

## 書き込み

1. 左右それぞれ、リセットを素早く2回押し、出てきたドライブに `zmk-reset.uf2` をコピーする。
2. もう一度リセットを2回押し、右手側に `zmk-right.uf2`、左手側に `zmk-left.uf2` をコピーする。
3. 左右のリセットを1回ずつ、ほぼ同時に押す。
4. PC の Bluetooth から古い Cornix を削除し、ペアリングし直す。

RMK に戻すときは、RMK の UF2 を左右に書き込む。ブートローダーの領域は変更しない。

## 操作

初期のキー配置は `main` の `keyboard.toml` と同じ。

| 操作 | キー |
| --- | --- |
| 接続先 1 / 2 / 3 | `MO(2)` または `MO(3)` を押しながら、左端の列の上から2 / 3 / 4段目 |
| 今の接続先の登録を消す | `MO(3)` を押しながら `B` |
| USB と Bluetooth の出力を切り替える | `MO(3)` を押しながら `T` |

Vial は使えない。配置の変更は、左手側を USB でつないで [ZMK Studio](https://zmk.studio/) を使うか、`config/cornix.keymap` を編集する。

## もとにしたもの

| もと | 使った部分 |
| --- | --- |
| [clarityreg/zmk-cornix](https://github.com/clarityreg/zmk-cornix/tree/7fae3e2e131c17a0bc7df51e334825139df55352)（もとは [hitsmaxft/zmk-keyboard-cornix](https://github.com/hitsmaxft/zmk-keyboard-cornix)） | 基板の定義、LED 表示、固定した ZMK のコミット |
| [numachang/cornix-zmk-custom](https://github.com/numachang/cornix-zmk-custom) | `bt_ctlr_assert.c`。無線の内部エラーで固まらず、再起動させる |

送信出力は左右とも +8 dBm。

## ビルド

Zephyr SDK 0.17.0（arm）、west、cmake、ninja が必要。

```bash
base=~/.cache/cornix-zmk
python3 -m venv $base/venv && $base/venv/bin/pip install west
mkdir -p $base/ws/config && cp config/west.yml $base/ws/config/
cd $base/ws && ../venv/bin/west init -l config && ../venv/bin/west update
../venv/bin/pip install -r zephyr/scripts/requirements-base.txt protobuf grpcio-tools setuptools
```

Zephyr SDK は `$base/zephyr-sdk-0.17.0` に展開する。準備後に `./build.sh` を実行すると、`dist/` に3つの UF2 ができる。
