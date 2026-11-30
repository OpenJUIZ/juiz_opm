# 0020 Claude 用の skill は juiz_opm リポジトリに置き、リポジトリを Claude Code のプラグインにもする。Step 10 は 10a〜10c に分ける

- 状態: 採用(案)
- 日付: 2026-11-30

## 背景

roadmap の Step 10 は「Claude 用の skill、juiz 本体の `juiz opl`、公式サイト」で、置き場所の違う 3 つの仕事をまとめていた。skill は juiz_opm、`juiz opl` は juiz、公式サイトは OpenJUIZ.github.io にあり、1 Step = 1 PR に収まらない。

[0003](0003-separate-repository.md) で「Claude も同じ道具を使えるようにしたい」とした。道具は Step 9.5 で `juiz_opm` 1 本になり([0018](0018-one-command-and-release.md))、配布物もある。Claude が juiz の構成図を頼まれたとき、この道具を使い、仕様の決まり(図は略式図 1 種類、描いたものはモデルどおり)を守るための手引きが要る。

## 決めたこと

1. **Step 10 を 3 つの PR に分ける。**
   - 10a(この決定): Claude 用の skill。juiz_opm に置く。
   - 10b: juiz 本体の `juiz opl`。juiz に置く。juiz_opm の取り込み方(PATH の `juiz_opm` を呼ぶか、crates.io に公開して依存するか)は別の決定で決める。
   - 10c: 公式サイトに skill と `juiz opl` の使い方を載せる。
2. **skill は `skills/juiz-opm/` に置く。** `SKILL.md` に仕事ごとの手順(conf から図、動いている System から、設計を OPL で書く、OPX、描くものを選ぶ)と検査の直し方、`references/juiz-opl.md` に juiz の形の早見表と図の読み方、`examples/` に手で書いた juiz-OPL(Container・push・p_apply・EC・計画中の Process、Topic)を置く。
3. **skill は道具を呼ぶだけで、道具の仕事を自分でしない。** モデルは `juiz_opm` で作り、検査し、図を描く。skill には次の決まりを書く。
   - 図は `juiz_opm draw` の略式図 1 種類。手で描き直したり、別の種類の図を作ったりしない([0011](0011-abbreviated-diagram.md))。
   - 図に載せるものは選んでよいが、描いたものはモデルどおりにする。省くときは OPL の文を消さず、XML の OPD で選ぶ。
   - OPL を書いたら `check` で誤りを 0 にし、`opl fmt` で正規形にしてから見せる。
   - 注釈の鍵と値を作らない。分からない型名・引数名は推測せず、conf・manifest・System から取るか人に聞く。
4. **リポジトリを Claude Code のプラグインとマーケットプレイスにする。** `.claude-plugin/plugin.json`(プラグイン `juiz-opm`、版は workspace と同じ)と `.claude-plugin/marketplace.json`(マーケットプレイス `juiz-opm`)を置く。入れ方は次のどれか。
   - Claude Code: `/plugin marketplace add OpenJUIZ/juiz_opm` の後 `/plugin install juiz-opm@juiz-opm`。
   - Claude Code(手で): `skills/juiz-opm` を `~/.claude/skills/` か、プロジェクトの `.claude/skills/` に写す。
   - claude.ai: `skills/juiz-opm` を zip にして、設定の skill に上げる。
5. **skill の文書は日本語で書く**([CLAUDE.md](../../CLAUDE.md))。frontmatter の description には、英語で頼まれても選ばれるよう英語の語も並べる。OPL は英語のまま。
6. **skill の中身を CI で確かめる。** crates/juiz_opm/tests/skill.rs で、examples の OPL が `check` を誤りなしで通り、正規形で、conf にできること、SKILL.md の frontmatter(name、1024 字以内の description)、skill の中の相対リンクの先があること、plugin.json の版が workspace の版と同じことを見る。

## 理由

- skill の中身は juiz_opm の仕様と道具の使い方なので、同じリポジトリに置くと仕様と一緒に直せ、版も揃う。
- プラグインにすると、Claude Code では 2 行で入り、更新もマーケットプレイスから取れる。手で写す入れ方も残るので、プラグインを使わない人や claude.ai でも使える。
- 道具を呼ぶだけにすると、OPL の文法や図の規則が skill と道具で食い違わない。早見表は仕様の抜き書きで、正本は spec/ のまま。
- 例を CI で検査すると、仕様や道具が変わったときに skill の例が古くなったことに気付ける。

## 影響

- skills/juiz-opm/、.claude-plugin/、crates/juiz_opm/tests/skill.rs を足した。
- 版を上げるときは .claude-plugin/plugin.json の version も上げる(テストが見る)。
- README と docs/usage.md に skill の入れ方を足した。
- roadmap の Step 10 を 10a〜10c に分けた。
