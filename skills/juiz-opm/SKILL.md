---
name: juiz-opm
description: juiz のシステム(conf、動いている System、設計中の構成)を OPM のモデル(juiz-OPL)にし、検査し、略式図(SVG/PNG)や OPX にする。juiz の構成図を描く、conf を説明する、設計を juiz-OPL で書く・直す、OPL から conf を作るときに使う。Use for juiz system diagrams, juiz-OPL, OPM models of juiz confs.
---

# juiz-opm

juiz のシステムを OPM(ISO 19450)のモデルとして扱う。正本は文(juiz-OPL)で、図はそこから道具で描く。コマンドは `juiz_opm` 1 本。

## 大事な決まり

- **モデルは完全な OPM のまま持つ。** 図は略式図 1 種類だけで、`juiz_opm draw` が描く。図の形を手で描き直したり、別の種類の図(シーケンス図、配置図など)を作ったりしない。
- **図に何を載せるかは選んでよいが、描いたものはモデルどおりにする。** 省くときは OPL の文を消すのではなく、XML の OPD で選ぶ(下の「描くものを選ぶ」)。
- **OPL を書いたら必ず `juiz_opm check` を通す。** 誤り(`error[...]`)が 0 になるまで直す。`opl fmt --write` で正規形にしてから人に見せる。
- **OPL は英語。** 名前と文は英語のまま書き、説明は会話の言葉で添える。
- **注釈(`[...]`)を作らない。** 使える鍵は [references/juiz-opl.md](references/juiz-opl.md) の表にあるものだけ。分からない値(型名、引数名)は推測せず、conf・manifest・動いている System から取るか、人に聞く。

## 道具を用意する

```sh
juiz_opm --version
```

無ければ、どちらかで入れる。

- 配布物: <https://github.com/OpenJUIZ/juiz_opm/releases> から OS に合う圧縮ファイル(`juiz_opm-v<版>-x86_64-unknown-linux-gnu.tar.gz` など)を落として展開し、`juiz_opm` を PATH に置く。
- ソースから(Rust が要る): `cargo install juiz_opm`(crates.io に無い版や main の最新は `cargo install --git https://github.com/OpenJUIZ/juiz_opm juiz_opm`)

図の SVG には Graphviz の `dot`、PNG にはさらに `rsvg-convert`(librsvg)が要る。検査・変換・OPX には要らない。juiz 本体に `juiz opl` があれば、`juiz opl <引数>` は `juiz_opm <引数>` と同じ。

## 仕事ごとの手順

### conf から図を描く・conf を説明する

```sh
juiz_opm from-conf my_system.conf -o my_system.opl
juiz_opm check my_system.opl
juiz_opm draw -T png -o my_system.png my_system.opl   # SVG なら -T を省いて > my_system.svg
```

- 図を見せ、OPL の要点(どの Process がどの値を受けて何を出すか、push / pull、EC が何を周期で起こすか)を会話の言葉で説明する。読み方は [references/juiz-opl.md](references/juiz-opl.md)。
- conf だけでは、つながっていない引数・引数の順・readonly・データ型が分からない(OPL にも図にも出ない)。要るなら次の「動いている System から」を使う。
- conf の `option` や `plugins` はモデルの外なので、警告が出ても正常。

### 動いている System から作る

```sh
juiz -f my_system.conf -d &                           # juiz で動かす(既に動いていれば不要)
juiz_opm fetch http://127.0.0.1:8000 -o snap.json
juiz_opm from-conf --system snap.json my_system.conf -o my_system.opl   # conf の名前と並びを保つ
juiz_opm check --system snap.json my_system.opl       # J10(Composite の型名)も見る
```

conf が無ければ `juiz_opm from-system snap.json -o my_system.opl`。

### 設計を juiz-OPL で書く・直す

まだ conf の無い構成や、計画中の変更を描くとき。

1. 近い形の例から始める: [examples/camera_filter.opl](examples/camera_filter.opl)(Container、push 接続、p_apply、EC、計画中の Process)、[examples/topic_chatter.opl](examples/topic_chatter.opl)(Topic)。既存の conf があれば `from-conf` の出力から始める。
2. [references/juiz-opl.md](references/juiz-opl.md) の形どおりに文を足す。1 文 1 事実。名前は juiz の名前を `"..."` で囲んで使う。
3. まだ無いものには `status: planned`、作業中には `status: in_progress` と `refs: juiz#123` を付ける。図で色が変わる。
4. `juiz_opm check` を通し、`juiz_opm opl fmt --write` で正規形にする。
5. 図を描いて確かめる。conf が要るなら `juiz_opm to-conf my_system.opl -o my_system.conf`。

### OPCAT・OPCloud で開く

```sh
juiz_opm opx my_system.opl -o my_system.opz   # .opx なら gzip しない
```

### 描くものを選ぶ

OPL は図の層(OPD)を持たないので、OPL から描くとモデル全体が 1 枚になる。一部だけ描くとき・何枚かに分けるときは XML にして `<opm:diagram>` を足す。

```sh
juiz_opm opl to-xml my_system.opl -o my_system.opm.xml
# <opm:diagram> に載せる Thing の Appearance と suppressed_links を書く
juiz_opm draw -T png -o out/ my_system.opm.xml        # OPD ごとに out/<モデル>.<OPD>.png
```

書き方の例は <https://github.com/OpenJUIZ/juiz_opm/blob/main/examples/xml/tutorial.opm.xml>(SD は call の線を省き、SD1 は Container の周りだけ)。

## 検査の結果を直す

`check` の行は `ファイル: error[規則] id: 説明`。終了の状態は 0 が問題なし、1 が誤りあり、2 が使い方か読み書きの誤り。

よく出るもの:

| 規則 | 意味 | 直し方 |
| --- | --- | --- |
| J1 | Process の戻り値(value の output への `yields`)がちょうど 1 つでない | `"p" yields "p out".` と `"p out" is an object [role: value, value_kind: output].` |
| J2 | 引数の源が無い、`arg_index` が 0 から隙間なく並ばない | 引数ごとに `requires ... [arg: ..., arg_index: n]` を 1 本 |
| J4 | push 接続に invocation が無い(または pull なのにある) | push なら `"送り手" invokes "受け手".` を足す |
| J5 | ContainerProcess の持ち主が無い | `affects "container"`(書き込み)か `requires "container"`(readonly)を 1 本 |
| J7 | EC の形が足りない | examples の `ec0` の 6 文をそのまま使う |
| J8 | 実体がどの System にも入っていない | `"system" consists of ...`(Object)か `exhibits ...`(Process) |
| O1 | 名前に宣言の文が無い | `is a process` / `is an object` の文を足す。名前の綴りと引用を確かめる |

ec_cycle と Client に出る `warning[C8] ... changes nothing` は juiz の形からいつも出るので、直さなくてよい。

## もっと詳しく

- 文の形と注釈の鍵: [references/juiz-opl.md](references/juiz-opl.md)
- 仕様の正本(日本語): <https://github.com/OpenJUIZ/juiz_opm/tree/main/spec>(opl.md が文法、metamodel.md §9 が juiz の形と規則 J1〜J13、diagram.md が略式図、conf.md が conf との対応)
- 使い方の通し: <https://github.com/OpenJUIZ/juiz_opm/blob/main/docs/usage.md>
