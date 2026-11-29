# 0019 略式図の線のラベルと注記は、線・文字・記号と重ならない場所を探して置く

- 状態: 採用(案)
- 日付: 2026-11-29
- 補うもの: [0014](0014-abbreviated-renderer.md)(5 の「重なりはまだ避けない」を置き換える)

## 背景

0014 の 5 で、ラベルと注記の重なりは後に回した([spec/diagram.md](../../spec/diagram.md) §5)。サンプル 4 リポジトリの conf、System のスナップショット、examples、公式サイトのチュートリアルの図を描くと、次の重なりがあった。

- 線のラベルを線の中点の少し上に固定で置くため、斜めの線ではラベルの上を線が通る(`periodically invokes`、Transform、Pose 通知)。ラベルどうしや注記とも重なる。
- 引数名が楕円の中で Process の名前と重なる(namespace の `message`、control_loop の `velocity`)。
- System の枠の名前と種類(`system`)が重なる。
- ポートの注記に、ほかの線が重なる。

また、Container の詳細(型と生成時の値)が 1 行の長い JSON になって図の横幅を広げ(transformations で 2600px)、線のラベルの幅と層の間隔も横幅を広げていた。サイトのチュートリアルでは横長の図が小さく表示される。

## 決めたこと

記号と表記(diagram.md §3)は変えない。配置だけを変える。

1. **線のラベルは置き場所を探す。** 線を全部引いてから、ラベルごとに線上の 7 か所(中点から両端へ)× 4 方向(線の上、下、右、左)を候補にし、文字・ポート・記号・置いたラベル・ほかの線・枠と重なる数が最も少ない候補に置く。同じ重なりなら中点に近く、線の上を選ぶ。
2. **ラベルの ` · ` で区切った部分は行を分ける。** `periodically invokes · 1 Hz` は 2 行になる。配置用の DOT のラベルも同じ行に分け、層の間に取る幅を減らす。
3. **注記は下か上の、重なりの少ない方にぶら下げる。** 既定は今までどおり(中ほどより下のポートは下、上のポートは上)。線を引いてから決める。
4. **楕円の幅は、引数名が名前と型に重ならない幅まで広げる。** 名前の幅だけで決めた楕円(名前に余白を足した幅。前より狭い)から始め、重なるあいだ広げる。
5. **Container と EC の詳細は 48 文字で折り返す。** `,` と空白のあとで行を分ける。
6. **ポートのある Process の本体に来る線は、楕円の上の左寄りに付ける。** Container の中の Process は前どおり左上(上は上の ContainerProcess に近いため)。線の曲がりは、端の向きに相手の端より遠くへ張り出さないようにする。
7. **層の間隔を狭くする。** Graphviz の `ranksep` を 0.9 から 0.6、`nodesep` を 0.5 から 0.4 にした。
8. **テスト。** examples、tests/conf の 56、tests/system の 16 の OPL を描き、文字どうしが重ならないことを確かめる(`texts_do_not_overlap`)。

## 理由

- 線の経路は自前のベジエのまま(0014 の 1)で、ラベルと注記の場所だけを選ぶのが小さな変更で済む。経路まで Graphviz に任せると、ポートの位置を Graphviz が知らない問題が戻る。
- 候補を数えて選ぶ方法は、結果が入力だけで決まり(乱数を使わない)、同じモデルからは同じ図になる。

## 影響

- 69 枚の図で、重なり(文字と文字、文字と線)は 68 件から 14 件に、文字どうしの重なりは 16 件から 1 件(Graphviz で描く coffee_making の State)になった。残りは、Graphviz で描く OPM の図(coffee_making)、図の外に置かれる Object を通る線、線が別の楕円の上を通るもの(線の経路の問題)である。
- 横幅は transformations(python)で 2616px から 1526px、talker_listener で 1028px から 907px になった。サイトのチュートリアルの図は作り直す。
- diagram.md §5 から「注記とラベルを線と重ならないように置く規則」を外し、残る問題として線の経路を書いた。

## 前と後

| 図 | 前 | 後 |
| --- | --- | --- |
| チュートリアル 4 章(talker_listener) | [前](0019/talker_listener_before.png) | [後](0019/talker_listener_after.png) |
| transformations(python) | [前](0019/transformations_before.png) | [後](0019/transformations_after.png) |
| namespace(rust) | [前](0019/namespace_before.png) | [後](0019/namespace_after.png) |
| examples/opl/tutorial.opl | [前](0019/tutorial_before.png) | [後](0019/tutorial_after.png) |
