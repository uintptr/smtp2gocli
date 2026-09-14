# smtp2go

A command-line client for the [SMTP2GO v3 API](https://developers.smtp2go.com/reference/general-api-resources).

Covers all 69 documented endpoints across email, SMS, statistics, domains,
templates, webhooks, suppressions, subaccounts, API keys, SMTP users, IP Auth
and the allow lists.

## Install

### Quick install (Linux/macOS)

```sh
curl -fsSL https://raw.githubusercontent.com/uintptr/smtp2gocli/main/scripts/install.sh | bash
```

Installs the latest release binary to `~/.local/bin`. Linux x86_64, Linux
arm64, and macOS arm64 only.

### From source

```sh
cargo install --git https://github.com/uintptr/smtp2gocli
```

Or build locally:

```sh
cargo build --release
# binary at ./target/release/smtp2go
```

## Authentication

The API key is read, in order of precedence, from `--api-key`, the
`SMTP2GO_API_KEY` environment variable, or a `.env` file in the working
directory:

```bash
echo 'SMTP2GO_API_KEY=api-your-key-here' > .env
```

`.env` is gitignored. The key is held in a `secrecy::SecretString` so it is not
printed by debug formatting, and it is sent in the `X-Smtp2go-Api-Key` header
rather than in the request body.

## Usage

```
smtp2go [OPTIONS] <COMMAND>
```

Global options, accepted by every subcommand:

| Flag | Description |
| --- | --- |
| `--api-key <KEY>` | API key (env: `SMTP2GO_API_KEY`) |
| `--region <REGION>` | `global` (default), `us`, `eu`, or `au` |
| `-o, --output <FORMAT>` | `pretty` (default), `compact`, or `table` |
| `--max-retries <N>` | Retries on 429/5xx, default 4 |
| `-q, --quiet` | Suppress the stderr progress spinner |

Responses go to stdout; progress and diagnostics go to stderr, so output pipes
cleanly into `jq`.

### Sending mail

```bash
# Simple text email
smtp2go email send \
  --sender "Support <help@example.com>" \
  --to "user@example.com" \
  --subject "Hello" \
  --text-body "Hi there"

# HTML from a file, with an attachment and a custom header
smtp2go email send \
  --sender help@example.com \
  --to user@example.com \
  --subject "Your report" \
  --html-file report.html \
  --attach ./report.pdf \
  --header "Reply-To: noreply@example.com"

# Using a stored template
smtp2go email send \
  --sender help@example.com \
  --to user@example.com \
  --template-id welcome \
  --template-data '{"name":"Ada"}'

# Or read the substitution values from a file
smtp2go email send ... --template-data @vars.json
```

Local files passed to `--attach` and `--inline` are read and base64-encoded for
you, with the MIME type inferred from the extension. `--attach-url` instead has
the API fetch the file itself.

### Batch sending

`--file` takes a JSON array of email objects, each shaped like an `email send`
body. Batches larger than the API's 1000-per-request limit are split
automatically, with a progress bar across chunks:

```bash
smtp2go email batch --file campaign.json
cat campaign.json | smtp2go email batch --file -
```

### Reporting

```bash
smtp2go stats summary
smtp2go stats history --group-by sender --start-date 2026-09-01
smtp2go activity search --event-type bounce --limit 100 -o table
```

### Managing the account

```bash
smtp2go domain view -o table
smtp2go suppression add --email-address user@example.com
smtp2go template search --tag onboarding
smtp2go webhook add --url https://example.com/hook --event delivered --event bounce
smtp2go api-key view -o table
```

Every group supports `--help`, for example `smtp2go webhook --help`.

### Escape hatch

Any endpoint can be called directly, which keeps endpoints added after this
build reachable:

```bash
smtp2go raw /stats/email_cycle
smtp2go raw /template/search --data '{"page_size": 5}'
smtp2go raw /users/smtp/edit --patch --data @changes.json
```

## Behaviour notes

- **Optional fields are omitted, not nulled.** The API treats an absent key as
  "leave unchanged", so a flag you do not pass is left out of the request body
  entirely rather than sent as `null`.
- **Boolean flags are tri-state.** `--open-tracking-enabled` means true,
  `--open-tracking-enabled false` turns the setting off, and omitting it leaves
  it alone.
- **429 and 5xx responses are retried** with exponential backoff, honouring the
  `Retry-After` header and capping any single wait at 60 seconds.
- **`email send` returns 200 even on partial failure.** The response's `failed`
  and `failures` fields are surfaced, and a non-zero `failed` count is logged
  as a warning.

## Development

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```
