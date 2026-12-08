# 0024 Composite の match は type が match の node と、on の値の State と condition で表す

- 状態: 採用(案)
- 日付: 2026-12-08
- 補うもの: [0023](0023-follow-juiz-0.12.md)(Step 11b)

## 背景

juiz 0.8.0 で Composite の式に `match` と `ref` が入った(juiz の composition.md §3.5)。`on` の子がレコードの union を返し、その枝ごとに `cases` の `then`(か `default`)の式を 1 つだけ評価して、その値が match の値になる。`as` を付けた case の中では、`ref` で包みを外した中身を引数に渡せる。サンプルの navigation_match(rust・python)が使う。

今までの Composite の形(metamodel §9.5)は、node(子の呼び出し)が引数を value で受けて value を返す木で、InZoom の steps が評価順(J9)。ここに「選んだ枝だけを評価する」ことを足す。

考えた形:

- A. match を node の一種(juiz:type `match`)にし、枝の選択は OPM の condition で表す。
- B. match の node を作らず、枝の node が同じ value に result する。OPM では 1 つの Object を別々の Process が作ってよいが、J1(value は 1 つの Process からしか result を受けない)を崩し、`then` が `const`・`ref` の枝には Process が無いので表せない。
- C. 枝を XOR の Fan で束ねる。J13(juiz の要素は Fan を持たない)を崩し、const・ref の枝も表せない。

## 決めたこと

A にする。形は [spec/metamodel.md](../../spec/metamodel.md) §9.5。

1. match は role node の Process で、juiz:type は `match`、juiz:path は位置 P(composition.md §6)。結果は今の node と同じく、親の引数の value(intermediate)か Composite の value(output)へ result する。
2. `on` の式は位置 `P.on` の node で、その value(intermediate)を match が引数 `on`(juiz:arg_index 0)で受ける。
3. 各 case(と `default`)の値を、match が引数 `[<case>]`(`[null]`、`[default]`)で `cases` の順に受ける(juiz:arg_index 1 から)。値は、then が式なら位置 `P[<case>]` の node の value(intermediate)、const なら value(const)、ref なら `on` の value。`as` はこのリンクの juiz:as。
4. `on` の value は case ごと(と `default`)に State を持つ。State の名前は case の完全名(`null`、`default`)。case の中の node は、それを囲むいちばん内側の case の State からの condition の instrument を持つ(「その枝のときだけ動き、ほかは飛ばす」は OPM の condition の意味そのもの)。入れ子の match の `on` も外の case の中なので、外の condition を持つ。
5. `ref` は `on` の value から node への instrument で、juiz:ref に名前を持つ。conf に戻すときは juiz:ref から `{ref: 名前}` にする(どの `as` かを木から推さない)。
6. steps(J9)は `on`、case の順、`default`、match の順の深さ優先(composition.md §4 の 8 と同じ順)。condition のリンクは引数ではないので J2 は数えない。
7. 略式図では、`on` の value は出力ポートにまとめるので State は描かない。condition の線のラベルに `c · <名前空間を除いた case>` と書く。

## 理由

- 選んだ枝だけを評価することを、注釈ではなく OPM の condition で表せる(metamodel §9.1 の 1)。OPL でも「"d body[a.Hold]" occurs if "d body.on out" is "a.Hold", otherwise ... is skipped.」と読める。
- match が 1 つの node なので、J1(1 つの value は 1 つの Process から)と J13(Fan なし)を崩さず、const・ref の枝も同じ形で持てる。
- `[<case>]` の引数名は juiz のエラーの位置(`P[<case>]`)と同じ書き方で、引数の名前と重ならない。

## 影響

- 注釈 juiz:as・juiz:ref が増えた。juiz:type `match` は Composite の子の型名としては使えない名前になる(juiz も match を `child_type_name: match` と表示する)。
- `default` の State は「どの case にも当たらない」ことを表すので、レコードの名前ではない。
