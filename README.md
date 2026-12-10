# joy-uart

ROS 2 の `sensor_msgs/msg/Joy` を `rclrs` で購読し、`omuraisu-library` の C API でシリアルパケット化してから、COBS フレームを `serialport` で UART に送信します。

## ビルドと起動

ROS 2 Lyrical の `sensor_msgs`（Rust メッセージ生成済み）、Rust、C コンパイラを使用します。ROS 2 の環境を読み込んだシェルで実行してください。以下は Bash の例です。

```sh
source /opt/ros/lyrical/setup.bash
cargo run -- --ros-args -p serial_port:=/dev/ttyUSB0 -p baud_rate:=115200
```

既定の設定は `/dev/ttyUSB0`、115200 baud、8N1、フロー制御なしです。購読先は相対名 `joy`（ルート名前空間では `/joy`）です。変更する場合は `--ros-args -r joy:=/別のトピック名` を指定します。

## Joy の配列順

入力は `omuraisu-library` の Joy マッピングに合わせます。スティックは `[-1, 1]`、トリガーは解放時 `0`、全押し時 `1` です。ボタンは `0` が解放、非ゼロが押下です。入力元によって軸やボタンの順序とトリガーの値域が異なる場合は、送信元で変換してください。

| 配列 | インデックス順 |
| --- | --- |
| `axes` | 左 X、左 Y、右 X、右 Y、L2、R2 |
| `buttons` | Circle、Cross、Square、Triangle、十字キー上、下、左、右、L1、R1、L3、R3、Share、Options |

軸が 6 個未満、ボタンが 14 個未満、または使用する軸が値域外・非有限の場合、そのメッセージは送信しません。UART には、ライブラリが生成したチェックサム付き 11 バイトの `SerialPacket` を COBS エンコードした、終端 `0x00` を含む 13 バイトのフレームを送信します。パケット中の 16 ビットのボタン欄は C ライブラリのネイティブバイト順です。

`vendor/omuraisu-library` には、[omuraisu-library の b1a5330](https://github.com/omuct-robotclub/omuraisu-library/tree/b1a5330247a29d8bfde6b20937f8c066f25cb34f) から、使用する `controller_transport.c`、`cobs.c`、関連ヘッダーおよび MIT ライセンスを収録しています。Cargo がこれらの C ソースを静的リンクします。
