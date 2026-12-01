# 0021 4 つのクレートを crates.io に公開し、juiz の `juiz opl` はそれに依存する

- 状態: 採用(案)
- 日付: 2026-12-01
- 置き換えるもの: [0018](0018-one-command-and-release.md) の 4(crates.io への公開は後にする)

## 背景

Step 10b で juiz 本体に `juiz opl` を足す([0020](0020-claude-skill.md))。juiz は crates.io に公開している(juiz の .github/workflows/publish.yml)。crates.io のクレートは git の依存を持てないので、juiz_app が juiz_opm を git で取り込むことはできない。

取れる道は 2 つあった。

- `juiz opl` が PATH の `juiz_opm` コマンドを呼ぶ。juiz の依存は増えないが、使う人は juiz_opm を別に入れる。
- juiz_opm のクレートを crates.io に公開し、juiz_app がそれに依存する。juiz を入れるだけで済むが、公開した名前と版は取り消せない。

ysuga は 2 つ目を選び、公開してよいとした(2026-12-01)。

## 決めたこと

1. **opm_model、opm_opl、opm_graph、juiz_opm の 4 つを crates.io に公開する。** 名前は今のまま(2026-12-01 の時点で 4 つとも空いていた)。版は 4 つとも workspace の版で揃え、最初の公開は 0.2.0。
2. **クレートどうしの依存は workspace の `[workspace.dependencies]` に path と version の両方で書く。** 版を上げるときは workspace.package.version と一緒に上げる。
3. **公開は GitHub Actions で行う**(.github/workflows/publish.yml)。`v*` のタグを押すと、タグと 4 つの版が同じか確かめ、`cargo publish --workspace` で依存の順に公開する。手で走らせたときは `cargo package --workspace` だけを行う。リポジトリの secret `CARGO_REGISTRY_TOKEN` が要る。配布物(release.yml)も同じタグで作られる。
4. **公開できる形を CI で保つ。** rust.yml で `cargo package --workspace --locked` を走らせる。
5. **juiz_opm のコマンドをライブラリから呼べるようにする。** main.rs の中身を `juiz_opm::cli::run(prog, args)` に移した(opm_opl と opm_graph の cli と同じ形)。使い方の表示と誤りの文頭は `prog` にする。juiz は `juiz_opm::cli::run("juiz opl", 引数)` を呼ぶので、`juiz opl from-conf ...`、`juiz opl draw ...` のように juiz_opm の命令がそのまま使える。
6. **`juiz opl` の作り(juiz 側)は juiz の PR で決める。** juiz_app は `juiz_opm = "0.2"` に依存し、`juiz opl` の後の引数をそのまま渡す。系を作らない命令なので、`juiz idl` と同じく設定ファイルを読む前に分ける。

## 理由

- juiz を入れた人がそのまま `juiz opl` を使え、版も Cargo の依存で揃う。
- 4 つを同じ版で出すと、どれとどれが合うかを考えなくてよい。juiz 本体も 9 つのクレートを同じ版で出している。
- `cargo publish --workspace`(Cargo 1.90 から)は workspace の中の依存の順に公開し、途中で失敗しても公開済みのものは飛ばして続きから出せる。
- 公開は取り消せない(yank はできるが名前は残る)ので、タグを押す人(ysuga)だけが行う。

## 影響

- 版を 0.2.0 に上げた(.claude-plugin/plugin.json も)。
- `cargo install juiz_opm` で入るようになる(公開の後)。docs/usage.md と README を直した。
- 最初の公開には、ysuga が crates.io の API トークンを `CARGO_REGISTRY_TOKEN` に入れ、`v0.2.0` のタグを押す必要がある。
- roadmap の 10b を、10b-1(この決定、juiz_opm)と 10b-2(juiz の `juiz opl`)に分けた。
