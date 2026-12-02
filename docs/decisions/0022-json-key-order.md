# 0022 juiz_opm は serde_json の preserve_order を使わない。conf から作る JSON の鍵は符号位置の順にする

- 状態: 採用(案)
- 日付: 2026-12-02
- 補うもの: [0021](0021-publish-crates.md)

## 背景

0.2.0 を crates.io に公開し、juiz の juiz_app が juiz_opm に依存した(juiz PR #733)。juiz_opm は serde_json の feature `preserve_order` を有効にしていた。Cargo の feature は依存の木の中で合わさるので、juiz_app を含む juiz 全体の serde_json が挿入順の Map になり、juiz の .juizapp の manifest の書き出し(鍵が符号位置の順であることを前提にしたテスト `rust_abi_round_trips`)が変わった。

依存されるクレートが、依存する側の JSON の振る舞いを変えるのは良くない。juiz_opm で preserve_order に頼っていたのは、conf の `params` などのオブジェクトの鍵の順を OPL に写すところだけだった。

## 決めたこと

1. **juiz_opm は serde_json の `preserve_order` を使わない。**
2. **conf や動いている System から作る OPL の JSON の値(`params` など)は、オブジェクトの鍵を符号位置の順に書く。** conf にも鍵の順の意味はない(juiz は名前で引く)。モデルから conf に戻すときも同じ順になる。
3. opm_opl は JSON を自分で読み書きするので、OPL に書いた鍵の順は今までどおり残す([spec/opl.md](../../spec/opl.md) §9.3)。
4. 版を 0.2.1 にする。

## 理由

- juiz_opm を使う側(juiz)の serde_json の振る舞いを変えない。
- 鍵を並べ替えても値の意味は変わらず、正規形としてはむしろ一意に決まる。

## 影響

- tests/conf の transformations 系の OPL の `params` の鍵の順が変わった(8 ファイル)。
- 0.2.1 の公開には ysuga が `v0.2.1` のタグを押す必要がある。juiz PR #733 はその後に 0.2.1 を使う。
