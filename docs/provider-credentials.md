# The CLI providers: a login you already have is the default

Three providers do not call an endpoint: `claude-code`, `antigravity` and `codex` each run the
vendor's own CLI as a subprocess, one process per completion. atoma does not ship those CLIs.

If you have used one of them yourself, that login is what a run uses. Nothing has to be
produced, exported or stored: name the provider and the run authenticates the way you do.
Passing a credential is what you do when the run happens somewhere that login is not — CI, a
container, a fresh machine — and it is described below.

## The default: the login on this machine

| Provider | What the run authenticates with | You signed in by running |
| --- | --- | --- |
| `claude-code` | the CLI's own sign-in | `claude` (whatever its login prompt asks for) |
| `antigravity` | the token files under `~/.gemini/antigravity-cli/` | `agy login` |
| `codex` | `auth.json` under `$CODEX_HOME`, else `~/.codex/` | `codex login` |

Name the provider: `ATOMA_PROVIDER=codex`, or `provider: codex` in the agent definition.
Auto-detection keys on a credential in the environment, and with no credential there is
nothing for it to key on — so a run that is meant to use a login says which provider it is.

The CLI itself decides whether it is signed in; atoma does not refuse before it has asked. What
"using the login" means differs a little per CLI, because each keeps its state in its own way:

- **`claude-code`** — the run sets no `CLAUDE_CONFIG_DIR` and passes no token, so the CLI finds
  its own sign-in, exactly as it does when you run it. Where that is (a file under the CLI's
  config directory, the Keychain on macOS) is the CLI's business.
- **`antigravity`** — the token files a login left are copied into the run's own `HOME`, and a
  token the CLI refreshes during the run is copied back to the file it came from. Your own
  `agy`, and the next run, then start from the token the provider currently accepts. When there
  is no token file at all, none is written and file storage is not forced: a login the
  platform keyring holds is read by the CLI itself.
- **`codex`** — `auth.json` is copied into the run's own `CODEX_HOME` for the completion that
  needs it and removed with it, and a refresh is written back to your file. `CODEX_HOME` is
  still a directory of the run's own, because that is what keeps a user's or a repository's
  other MCP servers out of a run whose tools are the ones its tools file declares.

`atoma validate --credentials-present` is the early check, and it counts these logins: it
answers that the run can authenticate rather than demanding a variable. The login it can see is
the one in files; a login the platform keeps outside the filesystem (the macOS Keychain, an
`agy` profile in the keyring) is invisible to that check, which still does not stop the run.

The binary is a separate thing in all three cases. atoma runs `claude`, `agy` and `codex` from
`PATH` unless `ATOMA_CLAUDE_BIN`, `ATOMA_ANTIGRAVITY_BIN` or `ATOMA_CODEX_BIN` names another
one. Installing the CLI is the vendor's instructions rather than atoma's.

## Passing a credential instead

When the run has no login to use, hand it one as an environment variable or a repository
secret. The variable is also what selects the provider when `ATOMA_PROVIDER` is unset.

| Provider | Variable | The value is | Produced by |
| --- | --- | --- | --- |
| `claude-code` | `CLAUDE_CODE_OAUTH_TOKEN` | a long-lived OAuth token for a Claude subscription | `claude setup-token` |
| `antigravity` | `ANTIGRAVITY_OAUTH_TOKEN_FILE` | the *contents* of the token file `agy` wrote | `AGY_CLI_FORCE_FILE_TOKEN_STORAGE=1 agy login` |
| `antigravity` | `ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE` | the *contents* of the session file beside it, when the login wrote a pair | the same login |
| `codex` | `CODEX_API_KEY` | an OpenAI API key | the OpenAI platform's API keys page |

What atoma does with each of these once it has one — what it removes from the CLI's
environment, which directory the CLI's home becomes — is
[configuration.md](configuration.md#provider-selection). This page stops at handing it over.

### `claude-code`

`CLAUDE_CODE_OAUTH_TOKEN` is the token `claude setup-token` produces on a machine signed in to
a Claude subscription, and it is what makes the CLI spend that subscription rather than an API
account.

1. On a machine where Claude Code is signed in with the subscription, run
   `claude setup-token`. Its help describes it as "Set up a long-lived authentication token
   (requires Claude subscription)", and it ends by printing the token once — "Store this token
   securely. You won't be able to see it again." — with the line that says how to use it,
   `export CLAUDE_CODE_OAUTH_TOKEN=<token>`. The token is valid for one year.
2. Set `CLAUDE_CODE_OAUTH_TOKEN` to that token, in the environment of the run or in a
   repository secret.

No file has to be kept: the secret is the token itself. A run given the token points
`CLAUDE_CONFIG_DIR` at a directory of its own, so that token is what authenticates it and
nothing left on the machine is spent by accident.

`ANTHROPIC_API_KEY` is not a second way to do this. It is `anthropic`'s credential — an API
account billed per token — and a run holding both it and `CLAUDE_CODE_OAUTH_TOKEN` is refused
by auto-detection, which names both rather than choosing. Use one; if both have to be present
in one environment, name the provider with `ATOMA_PROVIDER` or the agent's `provider:`.

### `antigravity`

This one is the subscription's too, and it travels as a file's *contents*:
`ANTIGRAVITY_OAUTH_TOKEN_FILE` is the bytes of the OAuth token file `agy` writes under
`~/.gemini/antigravity-cli/`, not a path to it. The variable is named after the file because
that is how the person holding the value finds it.

1. On the machine that produces the token, run the login with the file-storage switch:

   ```bash
   AGY_CLI_FORCE_FILE_TOKEN_STORAGE=1 agy login
   ```

   A machine with no browser needs `--no-browser`: the login then prints the sign-in URL and
   asks for the authorization code the browser gives you.

   The switch is the login's half of what a run given a token does for itself: the run sets
   `AGY_CLI_FORCE_FILE_TOKEN_STORAGE=1` in the CLI's environment so `agy` keeps the token in
   the file it writes under `~` rather than in the platform keyring.

2. Look at what the login left:

   ```bash
   ls ~/.gemini/antigravity-cli/
   ```

   It is one of two shapes: `antigravity-oauth-token`, or the pair
   `antigravity-oauth-token-unified` and `antigravity-oauth-token-unified-session`.

3. Put the contents of the token file in `ANTIGRAVITY_OAUTH_TOKEN_FILE` —
   `antigravity-oauth-token`, or `antigravity-oauth-token-unified` if the login wrote the
   pair. Which shape it was does not have to be recorded anywhere: a run writes the
   credential under every name a login uses, so a CLI finds it under the name its own version
   wrote.

4. If you have the pair, put the contents of `antigravity-oauth-token-unified-session` in
   `ANTIGRAVITY_OAUTH_TOKEN_SESSION_FILE`. If that file is empty — it was, on the machine this
   shape was measured on — leave the secret unset instead of creating an empty one: GitHub
   cannot store an empty secret, and a run given no session writes the empty file the login
   itself would have left.

`GEMINI_API_KEY` and Google Cloud ADC are not substitutes: this provider removes
`GEMINI_API_KEY`, `GOOGLE_API_KEY`, `AGY_ADC_AUTH` and `GOOGLE_APPLICATION_CREDENTIALS` from
the CLI's environment, because each bills a different account from the subscription the
provider exists to spend.

**Rotation with a secret.** `agy` rewrites the token file when it refreshes the token, and a
run cannot write a secret. The run that sees the rewrite warns that the value in
`ANTIGRAVITY_OAUTH_TOKEN_FILE` is now stale and keeps using the rotated token for the rest of
that run; the next run starts from the secret, which no longer authenticates. The only repair
is this page's procedure again: log in, and replace the secret with the new file's contents. A
run using the machine's own login has no such problem: the refresh is written back to the file
the login left.

**Not verified.** Whether a login held in the platform keyring is used when a run points `HOME`
at its own directory. The run writes no token file in that case and does not force file
storage, which leaves the CLI to its own storage — but a Keychain or keyring entry may be
scoped to a home, and nothing here measured that. Everything this page says about a login in
files comes from a real one — the two shapes and their names, and that a refresh rewrites one
of them — and this provider's own side of it is tested against a stub.

### `codex`

`CODEX_API_KEY` holds an OpenAI API key, the name the CLI's own non-interactive documentation
gives for a scripted run, and the run is billed per token against that account. Issue the key
on the OpenAI platform, under API keys.

A `codex login` session is a different account — a ChatGPT subscription — and it is what a run
uses when no key is given. With a key, nothing of the login is read: `CODEX_HOME` is a
directory of the run's own and the key is what authenticates it.

`OPENAI_API_KEY` is not a second way to do it either: that key is `openai`'s, and it is
removed from the CLI's environment rather than spent here. A run holding both it and
`CODEX_API_KEY` is the ambiguity auto-detection refuses, so name the provider that should win
if both are present.
