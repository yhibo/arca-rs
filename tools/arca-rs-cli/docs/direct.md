# Issue from an application

[Español](direct.es.md) · [Invoice fields and reviewed submission](invoices.md) · [CLI](../README.md)

Use `arca --json --profile NAME invoice create FILE --issue ENV` when your application has already approved the sale. This single invocation validates the input, checks the remote series when applicable, journals the request and returns the result. Append `--pdf PATH` to save the PDF. No preview token or terminal is needed.

**`--issue production` can issue a real tax document.** Pin the executable, workspace, profile and environment in trusted application configuration. Keep customer input in JSON. Do not let it select a command, profile, key, output path or environment. The profile has to match the requested environment exactly. An active profile alone is insufficient.

## Try locally

Start with a fresh, private working directory and demo profile. These commands use fictitious data and never contact ARCA.

```sh
arca init --demo
arca --json invoice types
arca invoice example 11 | arca --json --profile "Taller Demo" invoice create - --issue sandbox --pdf demo.pdf --paper 80
arca invoice example 13 | arca --json --profile "Taller Demo" invoice create - --issue sandbox
```

The first result includes `"state":"simulated"`, `"submitted":false` and `"pdf_saved":true`. The PDF is a draft without a CAE or QR. The second request is a class C credit note. All 24 codes in `invoice types` have JSON templates. [Choose a family and check the required fields](invoices.md#json-request).

## Connect an authorized issuer

[Configure a profile and certificate for each environment](invoices.md#set-up-production). Supply the exact point, voucher number, issue date, buyer, amounts and applicable associations in your own file. Use decimal strings for amounts. Replace **every** example field. The production automation guard rejects known sample identities and bank details. It cannot determine whether your data or declarations are accurate.

Choose one command for the intended environment. The second command sends a **live** request.

```sh
arca --json --profile Practice invoice create test.json --issue homologation --pdf test.pdf
arca --json --profile Business invoice create sale.json --issue production --pdf sale.pdf
```

- Paper defaults to the issuer preference or A4. After the PDF path use `--paper a4`, `--paper 58` or `--paper 80`. Approved PDFs use the stored authorization. Homologation output carries a test warning.
- Choose a new path in a private directory. An existing file or link at the destination fails before dispatch. Publication uses [no-clobber file creation](https://docs.rs/tempfile/latest/tempfile/struct.NamedTempFile.html#method.persist_noclobber). A missing parent, a race or a full disk can still prevent printing after approval.
- `invoice new` and its domestic shortcuts also accept `--issue ENV` after the invoice options. Supply `--number N` outside sandbox. Prefer JSON for private data.
- To review first, omit `--issue`. Submit that reviewed draft with the existing `--submit --confirm ID` and, in production, `--approve TOKEN`. The two paths cannot be combined. A preview cannot reserve a number.

## Encrypted key and JSON in one pipe

With a key linked using `login --encrypted`, either pass the JSON as a file and the passphrase on stdin, or use `- --passphrase-line`. Write a nonempty passphrase of at most 4096 bytes, LF or CRLF, then one UTF-8 JSON value and EOF. No NUL, CR or LF inside the passphrase. Spaces are preserved. Limit the JSON to 1 MiB for a single voucher or 8 MiB for a batch. Without encryption use `-` with JSON alone. Previews never need the passphrase.

The line option requires an explicit remote submission and refuses an interactive stdin. One [bounded line read](https://doc.rust-lang.org/std/io/trait.BufRead.html#method.read_until) keeps the secret out of the JSON parser, arguments and journal. The CLI [clears its passphrase buffer on drop](https://docs.rs/zeroize/latest/zeroize/struct.Zeroizing.html). Protect the caller's memory, pipe, logs and output as well.

```python
import json
import subprocess

def issue_test(invoice, secret_bytes):
    # Obtain bytes in memory from your secret manager. Do not log the input.
    if not 1 <= len(secret_bytes) <= 4096 or any(c in secret_bytes for c in b"\0\r\n"):
        raise ValueError("Invalid passphrase line")
    result = subprocess.run(
        ["arca", "--json", "--profile", "Practice", "invoice", "create", "-",
         "--passphrase-line", "--issue", "homologation", "--pdf", "test.pdf"],
        input=secret_bytes + b"\n" + json.dumps(invoice).encode("utf-8"),
        capture_output=True, shell=False, check=False,
    )
    if not result.stdout:
        raise RuntimeError("Inspect the journal and stderr before continuing")
    return result.returncode, json.loads(result.stdout)
```

## Result contract

With `--json`, read the complete result on stdout **even on exit 3, 4 or 5**. Direct results include `mode: "direct"`, `profile`, `issuer`, `environment`, `state`, `id` and `submitted`. A single result normally includes `invoice`, `currency`, `total` and, for a recorded service reply, `authorization` with `cae`, `expires` and `codes`. `submitted` describes a dispatch during this invocation. A verified identical local success can return `reused: true` and `submitted: false`.

| Exit | Direct result | Action |
| --- | --- | --- |
| 0 | `approved`, `observed`, `completed` or local `simulated` | Check the environment and any observation codes. |
| 1, 2 | Operational or usage error | Read `error.code` and `error.message` on stderr. Check the journal if delivery is unclear. |
| 3 | `rejected` or batch stopped on rejection | Inspect the rejection before correcting it. |
| 4 | `pending`, `conflict` or uncertain batch stop | Preserve the original and reconcile. |
| 5 | Saved voucher, `pdf_saved: false` | Keep the authorization and recover only the PDF. |

Reviewed commands retain exit 3 for any decision requiring attention, including uncertainty or print failure. Parse `state` and `pdf_saved`. A missing `pdf_saved` means no final PDF attempt. The `recovery` and `pdf_recovery` arrays provide individual command arguments. Check them against the original profile and ID, select a new output path and use an argument list without a shell.

## Batches and recovery

```sh
arca invoice example batch > batch.json
arca --json --profile "Taller Demo" invoice batch batch.json --issue sandbox
```

Use a fresh demo profile for this example. It starts at number 1. In an authorized live integration use `arca --json --profile Business invoice batch sales.json --issue production`. The same stdin layouts apply. Send an array of 1–100 requests, consecutive by type and by export ID across E types. The CLI validates all rows locally first. Remote authorization is sequential. Each dispatch has its own journal entry. Earlier approvals survive a later interruption.

Read `rows`, `completed` and `submitted_count`. A stopped batch marks the first unresolved row and leaves later rows `not_attempted`. For `check_journal` inspect the local entry and remote numbering. Use each voucher ID for recovery and PDF output. The batch ID identifies the input and cannot be used as a voucher ID.

- For a lost reply, missing stdout or interrupted process, inspect `arca --profile Business invoice get ID` and the original series before any further action. Use `arca --profile Business invoice reconcile ID` for pending or conflicting entries. A missing remote result alone does not establish rejection. `journal_saved: false` means that storing the reply failed after reservation.
- After approval, use `arca --profile Business invoice pdf ID --output copy.pdf`. Never repeat issuance to recreate a PDF.
- Only after an explicit rejection and a fiscal change, use the same ID with `arca --json --profile Business invoice create corrected.json --correct-rejected --issue production`. Correct one voucher at a time. Prior rejections remain available through `invoice get ID`.

In a mixed batch, voucher numbers follow each type’s own series. The `export.id` values of E rows must be consecutive across types, even with domestic rows in between. Local review checks the sequence. Before submission, WSFEX must also confirm the last identifier.

## Numbering and concurrency

`invoice last TYPE` reads the series. It does **not** reserve a number. Use `last_export_id` for E, shared across E types. Processes using the same private `ARCA_HOME` acquire an [exclusive file lock](https://doc.rust-lang.org/std/fs/struct.File.html#method.try_lock) for the command. Contention fails immediately. Before each remote dispatch the CLI persists the request as pending. An unresolved attempt blocks that series and, for E, the issuer's other E series in the same environment and workspace. There is no automatic retry of a fiscal write.

Other workspaces, hosts and applications are independent. Serialize issuance across them by issuer, environment, point and type, and coordinate the shared export ID separately. Keep a durable mapping from business operation to voucher ID. A response can be lost after dispatch. The local journal cannot guarantee exactly-once delivery across systems.
