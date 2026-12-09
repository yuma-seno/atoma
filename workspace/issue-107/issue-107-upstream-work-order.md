# Issue #107 — claude-code transcript の保存・復元（上流 machinery への作業依頼）

状態（2026-12-09 の run 時点）:
- 再現: コード読解で確認済み。`save-agent-session.ts` は `saveSession(target, readFileSync(sessionPath, "utf8"), …)`（バンドル 427 行目）で 1 ファイルのみ。`restore-agent-session.ts` の `restoreSession` は `origin/atomaton-data:sessions/<type>-<number>/<agent>.json` の 1 パスのみを読む。
- この run を支える machinery は本リポジトリ main の `.github/atomaton-runtime/`（workflow が default branch から checkout）。上流は `yuma-seno/atomaton`（`UPSTREAM_REPOSITORY` 定数、release asset `atomaton-delivery.zip`）。上流 main の `src/entrypoints/machinery/save-agent-session.ts` / `restore-agent-session.ts` / `lib/atomaton-data.ts` は導入済み v0.38.0 と同じ挙動。
- 上流に同趣旨の issue / PR は無し（API 検索 total_count 0）。

推奨: Issue の案 1（兄弟ディレクトリを運ぶ）。案 2 は #100 受け入れ基準 (c) の変更であり、輸送の欠陥を仕様変更で覆うことになる。

## 作業依頼（yuma-seno/atomaton 側）

1. `src/entrypoints/machinery/lib/atomaton-data.ts` — `saveSession` / `restoreSession` に、session.json の `provider_items` から `claude-code` ポインタの `transcript`（相対パス）を集めて運ぶ経路を追加。store 上は `sessions/<type>-<number>/<agent>.d/<相対パス>`（例: `<agent>.d/claude-code/transcripts/<id>.jsonl`）。`sessionTargetPath` は変えない。
2. `src/entrypoints/machinery/save-agent-session.ts` — ポインタ参照の transcript を同じコミットで運ぶ。ポインタはあるがファイルが無いときは保存を失敗にしない（警告を出して session.json は保存）。
3. `src/entrypoints/machinery/restore-agent-session.ts` — `writeRestoredSession` の後、`<agent>.d/` 下を `dirname(--out)/` に書き戻す。
4. `archiveSession`（recover モードの退避）も `<agent>.d/` を一緒に退避する。
5. `prune-atomaton-data.ts` — ツリー全体が削除対象になるので動く見込みだが、`issueNumberOf` / `prunablePaths` がパスの形を決め打ちしていないか確認。
6. サイズ: per-file 上限は置かないを基準（transcript は 1 セッションの会話。伸びたら prune に任せる）。上限を置くなら「スキップ + 警告」。`claude-code/config/` は運ばない（ポインタが参照せず、CLI の状態を含みうるため）。
7. テスト（fake gh ハーネス）: save がポインタ参照の transcript を運ぶこと / restore が `--out` の隣に書き戻すこと / ファイルが無い save が警告で続行すること / archive が一緒に退避すること。

## 手順

上流で修正 → release → このリポジトリの `atomaton-update` で machinery を更新 → atomaton 上で claude-code の連続 2 run で復元を確認（atoma 単体の `--in-session`/`--out-session` は既に動く）。閉じる前に関連: PR #106（本体側は正しい、本文 "Known gap" に記載済み）、#25（この Issue が先に閉じる必要がある）。

## 確かめられなかったこと

- 実データ（実際の transcript ファイルが並んだ session dir）での保存・復元は実行していない。コード読解による再現。
- `prune-atomaton-data.ts` の `prunablePaths` 内部の細部は読んでいない（上流で確認する項目として挙げた）。
