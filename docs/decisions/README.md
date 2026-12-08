# 決めたことの記録

1 件 1 ファイルで、番号順に足していく。決めたことを後で変えるときは、元のファイルを書き換えず、新しいファイルで「置き換える」と書く。

各ファイルの形:

- 状態: 採用 / 保留 / 置き換え済み(どれに置き換えたか)
- 日付
- 背景、決めたこと、理由、影響

| 番号 | 題 | 状態 |
| --- | --- | --- |
| [0001](0001-use-opm.md) | juiz の設計を語る言語に OPM を使う | 採用 |
| [0002](0002-open-points.md) | 対応の未決事項 7 点の決定 | 採用 |
| [0003](0003-separate-repository.md) | 仕様と道具は juiz_opm リポジトリに置く | 採用 |
| [0004](0004-xml-interchange.md) | モデル交換形式は XML で、ISO 19450 の用語と juiz の名前空間を使う | 採用(0010 で条件を外した) |
| [0005](0005-metamodel-layers.md) | メタモデルはコア・図・juiz 拡張の 3 層にし、標準で表せることは注釈にしない | 採用(案、Step 2 で見直し済み(0006)) |
| [0006](0006-xml-format.md) | 交換形式の XML はメタモデルの名前をそのまま使い、注釈は juiz の名前空間の属性にする | 採用(0010 で条件を外した) |
| [0007](0007-opl-grammar.md) | juiz-OPL は 1 文 1 事実の英語の文にし、注釈は文末の括弧に書く | 採用(案。言い回しの一部は 0008 で置き換え) |
| [0008](0008-opl-wording-from-book.md) | juiz-OPL の言い回しを Dori の入門書に合わせる | 採用(案、ISO 19450 の本文で見直しあり) |
| [0009](0009-opm-model-crate.md) | opm_model はコアと図だけを型にし、他の名前空間は解釈せずに保って書き戻す | 採用(案。XML の名前は 0010 で決めた) |
| [0010](0010-settle-without-dori-reply.md) | Dori 先生の返事を待たず、交換形式の名前は今の形で決める | 採用 |
| [0011](0011-abbreviated-diagram.md) | 図は juiz の略式図 1 種類にし、何を描くかは図の作成者が選ぶ | 採用(案。Step 6 で見直す) |
| [0012](0012-opm-opl-crate.md) | opm_opl は opm_model の型に読み、正規形の文の順で id を作る | 採用(案) |
| [0013](0013-opm-graph-crate.md) | opm_graph は DOT を自前で書き、配置と SVG は Graphviz に任せる。Step 6 は 6a と 6b に分ける | 採用(案) |
| [0014](0014-abbreviated-renderer.md) | 略式図は記号にまとめてから Graphviz で配置し、SVG は opm_graph が描く | 採用(案) |
| [0015](0015-conf-round-trip.md) | conf との往復は conf だけで閉じ、正規形どうしを文字列で比べる | 採用(案) |
| [0016](0016-system-snapshot.md) | 動いている System はスナップショットにしてから書き出し、manifest にしかないものを足す | 採用(案) |
| [0017](0017-opx-export.md) | OPX は opm_graph が書き出し、OPD の無いモデルには OPD を作ってから書く | 採用(案。OPCAT で確認済み) |
| [0018](0018-one-command-and-release.md) | コマンドは juiz_opm 1 本にまとめ、タグを打つと CI が 4 種類の配布物を作る | 採用(案) |
| [0019](0019-label-placement.md) | 略式図の線のラベルと注記は、線・文字・記号と重ならない場所を探して置く | 採用(案) |
| [0020](0020-claude-skill.md) | Claude 用の skill は juiz_opm に置き、リポジトリを Claude Code のプラグインにもする。Step 10 は 10a〜10c に分ける | 採用(案) |
| [0021](0021-publish-crates.md) | 4 つのクレートを crates.io に公開し、juiz の `juiz opl` はそれに依存する | 採用(案) |
| [0022](0022-json-key-order.md) | juiz_opm は serde_json の preserve_order を使わない。conf から作る JSON の鍵は符号位置の順にする | 採用(案) |
| [0023](0023-follow-juiz-0.12.md) | juiz 0.12.0 に追従する。apply 接続・接続の case・run_on・名前のない型を持ち、Composite の match は 11b で決める | 採用(案) |
| [0024](0024-composite-match.md) | Composite の match は type が match の node と、on の値の State と condition で表す | 採用(案) |
