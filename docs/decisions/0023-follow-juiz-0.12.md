# 0023 juiz 0.12.0 に追従する。apply 接続・接続の case・run_on・名前のない型を持ち、Composite の match は 11b で決める

- 状態: 採用(案)
- 日付: 2026-12-08
- 補うもの: [0015](0015-conf-round-trip.md)(conf との往復)、[0016](0016-system-snapshot.md)(動いている System)

## 背景

juiz_opm の conf との往復(Step 7)と動いている System の書き出し(Step 8)は juiz 0.5.0 のころに作った。juiz は 2026-12-07 に 0.12.0 になった。間の変更を調べた。

- 0.11.0・0.12.0(リファクタリング #742)は Rust の API の名前と型の整理で、**ワイヤの JSON・conf のキー・CLI の表示は変えていない**(juiz の docs/refactoring/config-profile-types-0.12.md)。HTTP の `*/profile_full` は `*/profile` の古い名前として残っている(juiz_core の brokers/crud/api.rs の `LEGACY_PROFILE_FUNCTION`)。
  - juiz 0.12.0 をビルドし、juiz_examples_rust の 11 本と juiz_examples_python の 4 本を動かしてスナップショットを取り直した。rust の 10 本は書き出す OPL が 0.5.0 のときと一字一句同じだった。python と rust の typed_pose は、Python の基本型の戻り値に型が付いた(juiz 0.6.1、datatype.md)ので `juiz:datatype` が増えただけだった。
  - juiz 0.12.0 の `juiz opl`(juiz_opm 0.2.1 に依存)はそのまま動く。
- 0.6.0〜0.8.0 の条件付きデータフロー(juiz の conditional-dataflow.md、composition.md §3.5)が、juiz_opm に無い。サンプルの relocalization・navigation_action・navigation_match(rust と python)を juiz_opm は読めなかった。
  - 0.6.0: 接続の型 `Apply`(送り先の引数に値を入れるだけで、送り先を動かさない)と、Process の `run_on: updated`(新しい入力が届いた周期だけ動く)。conf の `connection_type: Apply` は誤りになり、`run_on` は params に入っていた。**動いている System の `Apply` の接続は黙って push として書き出していた**(不具合)。
  - 0.6.0・0.7.0: 戻り値の型に `T?` とレコードの union(`union { null, a.A, a.B }`)。juiz:datatype の検査と XSD がこれらの表示名を誤りにした。
  - 0.7.0: 接続の `case`(レコードの union の枝ごとに流し先を分ける)。読み飛ばして警告を出していた。
  - 0.8.0: Composite の式の `match`(枝ごとに次に評価する式を選ぶ)と `ref`。Composite を読めなかった。

## 決めたこと

1. Step 11 を「juiz 0.12.0 への追従」とし、2 つに分ける。11a は 2〜5、11b は Composite の `match`(OPM での形を決める必要がある)。
2. **apply 接続**は、push・pull と同じ接続の instrument で、`juiz:connection` の値 `apply` で表す。invocation は持たない(受け手を動かさないので、pull と同じ)。
3. **接続の `case`** は、接続の instrument に付ける注釈 `juiz:case`(レコードの完全名)で表す。J3 に「juiz:case は juiz:connection のあるリンクにだけ付く」を足す。
4. **`run_on`** は、process・container_process に付ける注釈 `juiz:run_on`(`always` / `updated`)で表す。conf の決まったキーにし、params には入れない。conf に書いたとおり(`always` も)に往復させる。profile には `updated` のときだけ出るので、スナップショットと conf を比べるときは `always` を書いていないのと同じに扱う。
5. **juiz:datatype** は juiz の型の表示名を持つ。名前付き型は完全名(今までどおり)、名前のない型は JIDL の書き方(`long?`、`array<a.B>`、`union { null, a.A, a.B }`)。略式図の出力ポートの型は、指紋と名前空間を外して書く(`union { null, A, B }`)。
6. 略式図では apply 接続を細い点線にし(juiz の管理画面と同じ)、`case` はラベルに `case: <名前空間を除いた名前>` を足す。
7. サンプルの relocalization・navigation_action(rust・python)を tests/conf と tests/system に足し、取り直したスナップショットで tests/system を置き換える。
8. クレートの版は 11b が済んでから上げる(opm_opl の注釈の表が変わるので 0.3.0)。公開した後に juiz の juiz_app の依存を上げれば、`juiz opl` も apply・case・run_on・match を読めるようになる。

## 理由

- apply は「値を引数に入れる」点で push・pull と同じ接続で、違うのは受け手を動かすかどうかだけ。OPM では受け手を動かすことを invocation で表しているので、それが無いことで apply を表せる。
- `case` は接続ごとの属性で、OPM の素の形(instrument)は変わらない。標準で表せないことだけを注釈にする(metamodel §9.1 の 2)。
- `run_on` は Process の動き方を変えるので、params(作るときに渡す値)に混ぜると、スナップショットと conf を比べられない(profile_part は params を除く)。

## 影響

- conf・OPL・XML に新しい注釈が 2 つ(juiz:run_on、juiz:case)増え、juiz:connection と juiz:datatype の値の範囲が広がった。古い juiz_opm はこれらを読めない(読めない注釈は誤りになる)。
- tests/system の python の OPL と rust の typed_pose の OPL に `juiz:datatype` が増えた。
