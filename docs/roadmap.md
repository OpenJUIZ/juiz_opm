# 進め方

1 Step を 1 PR とし、Step ごとに新しい作業スレッドで進める。

| Step | 内容 | 状態 |
| --- | --- | --- |
| 0 | リポジトリの土台、対応の仕様、決めたことの記録、調査の移植 | 済み(#1) |
| 1 | メタモデルの表(要素、状態、リンク、図の階層、juiz の拡張)を spec/ に書く。XML の書き方とは切り離す | 済み(#2) |
| 2 | 交換形式の XML と XSD、juiz 名前空間の仕様 | 済み(#3。名前空間と要素名は 0010 で今の形に決めた) |
| 3 | juiz-OPL の文法(EBNF)、整形式の規則、正規形 | 済み(#4。言い回しは入門書に合わせ直した(0008)。ISO 19450 の本文で見直す) |
| 4 | opm_model: メタモデルと XML の読み書き、コアの規則 C1〜C12 の検査 | 済み(#6、0009) |
| 5 | opm_opl: OPL の解析・検査・正規形での出力(check, fmt) | 済み(0012) |
| 6a | opm_graph: 描く範囲、OPM の形、実装状況の色、InZoom とまとめた線の DOT / SVG の描画(コマンド `opm_graph`) | 済み(0013) |
| 6b | opm_graph: 略式図([spec/diagram.md](../spec/diagram.md)、0011)の juiz の記号(ポート、Container、EC、System、Transform など) | 済み(0014) |
| 7 | juiz_opm: juiz の conf との往復と往復テスト、サンプル 4 リポジトリの題材 | 済み(0015。manifest にしかない注釈は Step 8 に回した) |
| 8 | 動いている System からの書き出し(profile_full)。conf に無い引数・引数の順・readonly・データ型・juiz:id を埋め、J10 を検査する([spec/system.md](../spec/system.md)) | 済み(0016。cpp・haskell のスナップショットも足した) |
| 9 | OPX の書き出しと OPCloud での確認 | 書き出しは済み(0017)。OPCAT で読めることを確認。OPCloud は契約が要るので未確認 |
| 9.5 | ツール化: コマンドを `juiz_opm` 1 本にまとめる、Linux・macOS・Windows の配布物、使い方の文書([usage.md](usage.md)) | 済み(0018) |
| 10a | Claude 用の skill(skills/juiz-opm)と Claude Code のプラグイン | 済み(0020) |
| 10b-1 | クレートを crates.io に公開できる形にする(cli をライブラリに、publish の workflow) | 済み(0021、0022。0.2.1 を公開) |
| 10b-2 | juiz 本体の `juiz opl`(公開した juiz_opm に依存) | 済み(OpenJUIZ/juiz#733。0.8.1 の次の版から) |
| 10c | 公式サイトに skill と `juiz opl` の使い方を載せる | 済み(OpenJUIZ/OpenJUIZ.github.io#140) |
| 11a | juiz 0.12.0 への追従: apply 接続・接続の case・run_on・名前のない型(`T?`、union)、スナップショットの取り直し | 0023(#24) |
| 11b | juiz 0.12.0 への追従: Composite の match と ref。済んだら 0.3.0 を公開し、juiz の `juiz opl` の依存を上げる | 0024(#24、11a と同じ PR)。0.3.0 に版を上げた |

題材づくり(サンプル 4 リポジトリ(spec/opm-mapping.md §7)の conf を手で juiz-OPL に書き起こす)は Step 1〜3 と並行してよい。
