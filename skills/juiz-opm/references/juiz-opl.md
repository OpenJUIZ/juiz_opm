# juiz-OPL の早見表

仕様の正本は [spec/opl.md](https://github.com/OpenJUIZ/juiz_opm/blob/main/spec/opl.md) と [spec/metamodel.md](https://github.com/OpenJUIZ/juiz_opm/blob/main/spec/metamodel.md) §9。ここは juiz の構成を書くのに要るところだけを抜き出した。

## 文の基本

- 文は `.` で終わる。1 文 1 事実。行頭の `#` からはコメント。
- 名前: 大文字で始まる英語の語の並び(`Camera`、`Main Loop EC`)はそのまま書ける。juiz の名前(`camera0`、`robot1/arm`)は `"..."` で囲む。`from-conf` は juiz の名前をそのまま使う。
- 末尾の `[...]` が juiz の注釈、`{...}` がコアの属性(`id`、`description` など)。順は `{...}` が先。
- Thing はどれも宣言の文をちょうど 1 つ持つ。宣言は使う文の後にあってもよい。

## OPM の文(juiz で使うもの)

| 文 | 意味 |
| --- | --- |
| `"x" is an object.` / `"x" is a physical object.` | Object(情報 / 物理) |
| `"p" is a process.` / `Client is an environmental process.` | Process / 系の外の Process |
| `"p" requires "v".` | instrument(使うだけ。引数、readonly の Container) |
| `"p" affects "c".` | effect(書き込む) |
| `"p" yields "v".` | result(生じる。戻り値、publish) |
| `"p" invokes "q".` / `"p" invokes itself.` | invocation(起こす) |
| `"t" initiates "p", which requires "t".` | event の instrument(Topic の subscribe、Pose 通知) |
| `"e" can be stopped or started.` / `"e" is initially started.` | State と初めの State |
| `"c" occurs if "e" is started, otherwise "c" is skipped.` | condition の instrument |
| `"c" changes "e" from started to stopped.` | 状態変化(one_shot_ec) |
| `"s" consists of "x".` / `"s" exhibits "p".` | 集約 / 属性(System が中身を持つ) |
| `"t" source "a" [end: source].` | 名前付きの構造リンク(Transform の端) |

## juiz の形

`role` が juiz の何かを決める。role の無い Thing は説明のための OPM の要素で、conf に写らない。

| juiz | OPL |
| --- | --- |
| System | `"sys" is an object [role: system, name: sys].` に、Container・EC・Topic・Transform を `consists of`、Process・ContainerProcess を `exhibits` |
| Process と戻り値 | `"p" is a process [role: process, name: p, type: <型名>].` `"p" yields "p out".` `"p out" is an object [role: value, value_kind: output].`(型が分かれば `datatype: juiz.Int64` など) |
| つながっていない引数 | `"p" requires "p a" [arg: a, arg_index: 0].` `"p a" is an object [role: value, value_kind: input].`(既定値が分かれば `default: 1`) |
| push 接続 | `"q" requires "p out" [arg: a, arg_index: 0, connection: push].` と `"p" invokes "q".`(両方要る) |
| pull 接続 | `"q" requires "p out" [arg: a, arg_index: 0, connection: pull].`(invocation は書かない) |
| apply 接続(juiz 0.6.0 から) | `"q" requires "p out" [arg: a, arg_index: 0, connection: apply].`(invocation は書かない。q は動かさず引数に値を入れるだけ) |
| 接続の case(juiz 0.7.0 から) | `[..., connection: push, case: examples.navigation.Hold]`(p の戻り値がレコードの union のとき、その枝だけ流す) |
| run_on(juiz 0.6.0 から) | `"q" is a process [role: process, ..., run_on: updated].`(新しい入力が届いた周期だけ動く) |
| p_apply | 引数の instrument に `applied: <JSON の値>`(`applied: "COLOR_BGR2GRAY"`、`applied: 3`) |
| Container | `"c" is a physical object [role: container, name: c, type: <型名>].`(物理でなければ `an object`。conf の決まったキー以外は `params: {"device":0}`) |
| ContainerProcess | `"cp" is a process [role: container_process, name: cp, type: <型名>].` に、書き込みなら `"cp" affects "c".`、readonly なら `"cp" requires "c".`。戻り値は Process と同じ |
| Topic | `"t" is an object [role: topic, name: t].`、publish は `"p" yields "t".`、subscribe は `"t" initiates "q", which requires "t" [arg: msg, arg_index: 0].` |
| EC(main_loop_ec) | `"e" is an object [role: ec, name: e, type: main_loop_ec, rate: 10].` `"e" can be stopped or started.` `"e" is initially started.` `"e cycle" is a process [role: ec_cycle].` `"e cycle" occurs if "e" is started, otherwise "e cycle" is skipped.` `"e cycle" invokes itself.` `"e cycle" invokes "p" [order: 0].` |
| EC(one_shot_ec) | 上の `invokes itself` の代わりに `"e cycle" changes "e" from started to stopped.` |
| 外からの call | `Client is an environmental process [role: client].` `Client invokes "p".` |
| CompositeContainer | `"r" is an object [role: composite_container, name: r, type: <型名>].` `"r" consists of "arm" [slot_name: arm].` |
| Transform | `"t" is an object [role: transform, name: t, translation: 0.1 0 0.5].` `"t" source "base" [end: source].` `"t" destination "arm" [end: destination].` |
| 実装状況 | 宣言かリンクの `[...]` の最後に `status: planned` / `in_progress` / `merged` / `defect` / `released`(省略は released)と `refs: juiz#123 juiz#456` |

Composite(式の木)と pose_listener の形は長いので、`from-conf` の出力か、juiz_opm の [tests/conf/](https://github.com/OpenJUIZ/juiz_opm/tree/main/tests/conf) の `*.opl`(サンプル 4 リポジトリの conf から作ったもの)を手本にする。Composite の match(juiz 0.8.0 から)は navigation_match.opl が手本(match は `type: match` の node、case は `on` の value の State と condition で表す)。

## 注釈の鍵

Thing に付ける: `role`、`id`(juiz の ID)、`name`、`namespace`、`type`、`datatype`、`value_kind`(`output` / `input` / `intermediate` / `const`)、`value`、`rate`、`use_memo`、`run_on`、`path`、`translation`、`rotation`、`writers`、`params`、`default`、`status`、`refs`。

リンクに付ける: `arg`、`arg_index`、`connection`(`push` / `pull` / `apply`)、`connection_name`、`case`、`as`、`ref`、`applied`、`order`、`slot_name`、`reference`、`initial`、`on_update`、`end`、`status`、`refs`。

値の書き方: 語は空白や `,` `[` `]` `{` `}` `"` を含むなら引用する。`params`・`default`・`applied`・`value` は JSON の値 1 つ。`refs`・`writers` は空白区切りの並び。

## 図の読み方(略式図)

| 図 | モデル |
| --- | --- |
| 楕円、中に名前、下に型名 | Process / ContainerProcess |
| 楕円の左の小さな丸と引数名(黒は接続あり、白は自分だけの引数) | 引数の instrument。`= 値` は既定値、`← 値 (p_apply)` は p_apply |
| 楕円の右の黒い三角と型 | 戻り値 |
| 太線 `push` / 細線 `pull` | 接続 |
| 太枠の箱、中の楕円に ✎(書き込み)か 👁(readonly) | Container と ContainerProcess |
| 角の丸い箱と State、`periodically invokes · 周期` の破線 | EC と bind 先 |
| 角の丸い大きな枠 | System |
| 太い青の線と白抜きの三角 | Transform |
| 塗りの色(緑: main に入った、黄: 作業中、灰: 計画、赤: 不具合) | `status` |

詳しくは [spec/diagram.md](https://github.com/OpenJUIZ/juiz_opm/blob/main/spec/diagram.md)。
