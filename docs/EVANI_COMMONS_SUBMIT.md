# Evani.commons submissions: what the Evani.app side must accept

The interface between Evani.Dev (the Evani.commons tab and `cargo xtask commons`) and Evani.App plus the Evani.app website, for
sending a reviewed round to Evani.app as a version **pending the owner's approval**. Evani.Dev's side is built (tab 1.5.89); this is
what Evani.App and the website must expose and check. The website, its approval screen and Evani.App's MCP server are not in this
repository.

The owner (Chris, 2026-11-17): "It doesn't matter who builds the model. It's that at least those models are reviewed by these ones that
we identify. And then they would then submit to the website. I guess through maybe an MCP and that would come to me for approval, and
once I approve it releases it onto the website as simple as that. Remember, all blocks must contain the reference prompts that we have.
Identified and the certified prompts cannot be changed by others. They can only be updated by us here. In other words by me."

DECISIONS.md "The reviewer is what must be trusted; certified reference prompts"; docs/EVANI_COMMONS.md section 4.

## 1. The rule

A round is **certified**, and may be submitted, when all of these hold:

1. **Its reviewer is a trusted model.** The model of the reviewer helper (the one the tab started for that column; its model as Evani.App
   reported it for that helper session, never words a helper or a page typed) is on the one allowlist,
   `tools/evani-commons-tab/trusted-models.js` (today Claude Opus 5.5+, Claude Fable 5.1+, OpenAI Sol 6.1+, any OpenAI Astra; the
   owner edits that file, nothing else changes who is trusted).
2. **The score is independent**: the reviewer is not the author.
3. **It was scored against the item's certified reference prompt**: the current version on Evani.app (id, version, hash).
4. **It was scored against the item's locked reference image** on Evani.app.

**The author is unrestricted.** Any model may build the round (`unknown` included); its model is recorded and shown, never checked.

Anything else is an **own version**: it stays in the maker's project and is never submitted.

**Nothing becomes public without the owner's approval on Evani.app.** A submission only ever enters the owner's approval queue.

## 2. The item card (`evani.commons.item({ asset, style })`)

Beside today's fields (`published`, `versions`, `area`, `reference_sha256`, `shot`, ...), the card names the item's certified reference
prompt:

| Field | Type | Meaning |
|---|---|---|
| `prompt` | string (at most 8000 characters) | The certified prompt's words. |
| `prompt_id` | string (`[A-Za-z0-9._:@/-]`, at most 160) | The prompt's id, e.g. `"geometry-cone@photoreal/prompt"`. Stable across versions. |
| `prompt_version` | integer, 1 and up | Bumped by exactly 1 by each owner update. |
| `prompt_sha256` | 64 hex | SHA-256 of `prompt` as UTF-8 bytes, exactly as stored. |
| `reference_sha256` | 64 hex | The locked reference image (as today). |

An item with no certified prompt leaves the four prompt fields out. The tab then flags the block ("Not certifiable yet: no certified
reference prompt ... Its rounds stay own versions until the owner certifies them") and never sends its rounds. The tab checks
`prompt_sha256` against its own hash of `prompt` and treats a mismatch as no certified prompt.

## 3. Who may change a certified prompt

- **Only the owner**, from his own click in Evani.commons (Tree → right-click an item → Edit reference prompt… → **Update certified
  prompt (owner)**, or **Certify this prompt (owner)** for an item with none).
- `evani.commons.status()` adds `owner: true` **only** when the signed-in Evani.app account is the site owner's. The tab shows the
  update button only then; the website must still refuse everyone else.
- New call, owner's account only, only from a real click in the visible tab (the same click check as `share`):

  ```text
  evani.commons.updatePrompt({ asset, style, prompt_id, from_version, text })
    -> { ok: true, prompt_id, prompt_version, prompt_sha256 }
     | { ok: false, why }
  ```

  `from_version` must be the item's current version (0 = certify a first version), else `{ ok: false, why: "changed meanwhile" }`. The
  answer's `prompt_version` is `from_version + 1`. Older versions stay readable; a submission scored against an older version is refused
  ("scored against an older certified prompt").
- Everyone and everything else only **proposes**: the editor's Save on a certified item, and the tab action `prompt_propose` (agents),
  store a proposal in the tab (`custom_tab_read prompt_proposals`), never applied. No worker, round, import (`commons import`,
  `commons_adopted`), package (`commons_packaged`) or `set_reference` / `new_reference` path changes a certified prompt; there is no
  update action for agents. (An optional later call `evani.commons.proposePrompt` could carry proposals to the website; not needed now.)

## 4. The package (`evani-commons/1`, additive fields)

`cargo xtask commons export` refuses to pack an uncertified round. A certified package's `commons.json` adds:

| Field | Meaning |
|---|---|
| `reference.prompt_id`, `reference.prompt_version`, `reference.prompt_sha256` | The certified prompt the round was scored against (export: `--prompt-id`, `--prompt-version`, `--prompt-sha256`). |
| `reference.prompt` | The prompt's words as the packer's brief passed them (display only: quoting may shorten it; the website uses its own text for the id and version). |
| `reference.locked` | `true`: `reference.sha256` is Evani.app's locked reference image (export: `--locked-sha256`, checked against the picture). |
| `score.reviewer_thread` | The reviewer helper's session id (export: `--reviewer-thread`). |
| `score.author_thread` | The author helper's session id, when known (export: `--author-thread`). |

`score.reviewer_model` and `score.author_model` are as before. The rest of the format is unchanged.

## 5. The trust block (on `evani.commons.autoShare` and `evani.commons.share`)

The tab sends `trust` only for a certified round:

```json
"trust": {
  "v": 2,
  "certified": true,
  "rule": "reviewer-trusted",
  "policy": "trusted-models/1",
  "reviewer_model": "gpt-6.1-sol",
  "reviewer_provider": "openai",
  "reviewer_model_source": "tab",
  "reviewer_thread": "<reviewer helper session id>",
  "author_model": "Sonnet 5.5 high",
  "author_provider": "",
  "author_trusted": false,
  "author_thread": "<author helper session id, or \"\">",
  "prompt_id": "geometry-cone@photoreal/prompt",
  "prompt_version": 3,
  "prompt_sha256": "<64 hex>",
  "reference_sha256": "<64 hex: the locked reference image>",
  "reference_locked": true,
  "approval": "owner",
  "round": 4
}
```

- `reviewer_model_source`: `"tab"` (recorded when the review was accepted from the reviewer helper the tab started), `"reviewer-thread"`
  (a review from before 1.5.88: Evani.App confirms the model from that session) or `"package"` (from `commons submission`, below).
- `author_*` is information only. `author_provider` is `""` when the author is not on the list.
- `approval` is always `"owner"`. There is no auto-approve field and none may be honoured.

## 6. The submit transport (the owner's default: a local MCP tool)

**Chosen shape: one checker in Evani.Dev, one tool in Evani.App.** The tab keeps sending through its existing bridge call
(`autoShare` / `share`, carrying `trust`). For any other caller (an agent, a script), Evani.App exposes one local MCP tool whose only
input is the package folder, so a caller can never supply model names or trust facts:

```text
tool  evani_commons_submit
in    { folder: string }      the project-relative package folder, e.g. "evani/commons/out/geometry-cone@photoreal-d17c2d954283"
out   { ok: true, state: "pending-approval", submission_id, item, prompt_id, prompt_version }
    | { ok: false, why }      plain words; nothing uploaded
```

What the tool does, in order:

1. Runs `cargo xtask commons submission <folder> --json` in the project. That command (Evani.Dev,
   `tools/xtask/src/commons_trust.rs`) verifies the package (content hash, paths, code safety) and prints one JSON line, the submission
   record `evani-commons-submission/1` (`state: "pending-approval"`, `approval: "owner"`, `content_hash`, `item`, `column`, `round` and
   the trust block above with `reviewer_model_source: "package"`), or exits non-zero with `commons submission refused: <why>` (reviewer
   off the list, no reviewer thread, no certified prompt, not the locked reference). `--write` also writes it beside the package as
   `<folder>.submission.json`. It never uploads.
2. Confirms the reviewer from **its own** record: `trust.reviewer_thread` is a helper session Evani.App started for this project's
   Evani.commons tab, and that session's reported model id is `trust.reviewer_model` (same family and version). Otherwise refuses.
3. Uploads the package as a user upload **pending the owner's approval** (the server's state `held`), with the record.

## 7. What the website must check before queueing an upload

Refuse (with a plain reason, shown on the tab's column) unless:

- `trust.v == 2`, `trust.certified == true`, `trust.approval == "owner"`;
- `trust.reviewer_model` is on the allowlist and Evani.App confirmed it from its own session record (section 6 step 2);
- `trust.prompt_id` and `trust.prompt_version` are the item's **current** certified prompt and `trust.prompt_sha256` its hash;
- `trust.reference_sha256` equals the item's locked reference image;
- the package's `commons.json` agrees with `trust` (`score.reviewer_model`, `reference.prompt_*`, `reference.sha256`);
- the static package checks pass (allowed paths, code safety, triangle budget, content hash), as today.

Do **not** check the author model. Then queue it for the owner's approval. Nothing is re-rendered or re-scored on the server.

## 8. Approval stays the owner's

- An upload goes live only by the owner's **Approve** on Evani.app (or his own real click on a tab Approve that calls the owner-only
  approve route). No automatic approval, no trust tiers that publish by themselves, no sampling that skips approval.
- Every refusal and every state (`held` = awaiting approval, `withdrawn`, refused) is read by the tab as today.

## 9. What can be verified, honestly

The only model identity anyone can check is the model id Evani.App reports for a helper session it started itself (rule 1 above; the
tab never takes a helper's own words). Anthropic and OpenAI give no signed proof of which model answered, so a modified copy of the app
could claim a model. That is why the owner's approval on Evani.app stays the real safeguard. The certified prompt and the locked image are
the website's own data, so a submission can't move its target.

## 10. Tests on Evani.Dev's side

- `node tools/studio/commons-tab-test/certify.mjs` (plain Node): the rule, any author, prompts, the owner-only change.
- `node tools/studio/commons-tab-test/trusted-review.mjs` (mock, headless): a block without a certified prompt is flagged; an author off
  the list with a trusted reviewer is sent as pending approval with trust v2; every write path only proposes; the owner's own click
  bumps the version; no approve call.
- `node tools/studio/commons-tab-test/trusted-send.mjs` (mock, headless): the 1.5.88 flow under the 1.5.89 rule.
- `node tools/studio/commons-tab-test/round-send.mjs` (mock, headless, with `mock-trust.js`: Evani.App's live trust v2 rules and words):
  section 11, one group per state change and per failure.
- `cargo test -p evani-xtask commons`: `export_packs_only_a_round_reviewed_by_a_trusted_model`,
  `a_certified_package_becomes_a_pending_approval_submission`, `the_same_round_packed_again_is_the_same_submission`,
  `commons_trust::tests::*`.

## 11. Robust sending (tab 1.5.93, `roundsend.js`)

The owner (2026-11-18, with his column 79 panel and an empty approvals page): "We need to make sure that this submission process is
robust ... it just needs to work." Every line on that panel was traced to its cause (read-only tab reads, the code at 1.5.91):

| What the panel said | Cause |
|---|---|
| "not sent: own version (not certified): reviewer: the tab has no record of its reviewer's model" | Rounds reviewed before 1.5.88 have no record of their reviewer helper, and nothing ever re-reviewed them (RC3). |
| "Packing round 1…" and "▶ Sending round 1 … automatically: packing" beside "Auto-send: not sent" | A send of round 1 (queued 14 Nov by a re-score against the locked picture) was retried at 08:45 while the column's decision said "not sent": two records drawn side by side (RC5). |
| (08:50) the send refused by Evani.App: "the reviewer's session has no review of round 1" | The re-score's send named the model the helper typed and the reviewer helper the column had when it was queued, never the helper that answered (RC1), and a retry and a package posted while packing reached Evani.App without the certification check (RC2). Evani.App's own check stopped it before any upload. |
| "Locked reference check: Re-score queued: round 2" | A re-score record made for a failed send stayed "waiting" for good once round 2 was sent another way (RC4). |
| "Server check: refused · server 2.0 · The owner didn't approve it: not approved" | Round 2's submission of 14 Nov, refused by the owner; "server 2.0" was the old server's own score. The line named no round and no date (RC5). |
| "Versions on Evani.app (0)" | True (nothing published), but it read like a failure. |

What the tab does now:

- **One gate, at the moment of hand-over.** Every step that could hand a send to Evani.App (queued, packing, packed, waiting for a
  click or the daily limit, a retry that is due) checks the round's certification then, with a fresh trust block. An uncertified send
  stops before Evani.App, and its line says why. The last check before the call refuses a hand-over with no trust v2 block at all.
- **Old rounds are re-scored by themselves.** A board column's best round that is uncertified only because it was reviewed before the tab
  kept its reviewer record (or against an older certified prompt) is re-scored by the column's own reviewer, against Evani.app's locked
  picture and the item's certified prompt. The tab starts it once the column is stopped and a helper place is free, stamps the helper it
  asked, and keeps the answer on the round (`r.trusted`: score, model from the tab's own record of that helper, its thread, the prompt and
  lock). The round's first score stays as it was; certification, the decision, the package and the trust block use the re-score. Older
  sends of that round that were never handed over are stopped with the reason (no second record of the same round).
- **It can't loop.** At most 2 tries; a request with no answer for 6 hours is given up and tried 10 minutes later; after that the column
  says "Needs a new round" (press Run again). Persisted in the board (`k.noise`, `r.trusted`) and the storage key `roundsend`, so a
  reload or restart carries on from where it was.
- **Refusals.** A round the owner refused is never sent again, unless his own reason asks for a resend ("Fix and resend": once, after a
  trusted re-score). A refusal from before trust v2 (17 Nov: the old server rendered and scored itself) allows one re-send after the
  re-score. A refusal from today's server is final; the server's reason is shown in its own words.
- **Never twice.** A send is recorded before the call; a reload or crash mid-send goes again by itself with the same package, and
  Evani.App answers `{ already: true, submission }` by its content hash (packing the same round again gives the same hash:
  `the_same_round_packed_again_is_the_same_submission`). A sent round is never handed over again.
- **Waits.** A server that can't be reached, or is busy, is Evani.App's `{ waiting, retry_after_ms }`: sent again by itself, up to 12
  times in a row. Evani.App restarting (the call throws) is tried 3 more times over about 2 minutes, then Failed with Retry and an error
  report. Evani.App signed out ("Sign in to the Evani library first", a 401) is a wait, never a dead end: while Evani.App reports itself
  signed out, sending is paused with its own words, and it goes on by itself once signed in.
- **A column no longer on the board** can't have its round re-scored by its own reviewer: such rounds are listed in `commons_status`
  `needs_new_round[]` with the plain reason, and the tree's right-click menu notes them on the item. A new round of the item sends it.
- **One line per column.** `rsState(k)` is the column's one state; the read `commons_status` has it as `columns[].round_state`. The
  decision, the package mirror, an old server record ("Earlier on Evani.app: … (date): reason") and a stale lock line no longer
  contradict the send line.

### What each status means

| The column says | What it means | What happens next |
|---|---|---|
| Needs a trusted re-score (queued / waiting) | The best round was reviewed before the tab kept its reviewer record, so it can't be sent as it is. | The column's own reviewer scores it again once the column is stopped and a helper place is free. Nothing to press. |
| Trusted re-score running | The reviewer is scoring it against the locked picture and the certified prompt. | Certified, packed and sent by itself. |
| Trusted re-score failed, trying again | The reviewer didn't answer in time, or its answer couldn't be certified. | Tried once more. |
| Needs a new round | Two re-scores didn't give a certified result, or there is no picture to score. | Press Run again on the column; nothing is sent meanwhile. |
| Needs a trusted reviewer | The column's reviewer runs a model that isn't on the trusted list. | Pick a trusted reviewer model in the column's settings. |
| Queued to pack · Packing · Packed, sending · Sending | A certified round on its way. | Goes by itself. |
| Paused | Evani.App says sending can't happen yet (signed out, the server not ready, Ask before sending on). | Goes by itself when that changes. |
| Waiting to send again | Evani.App or the server asked to wait, or Evani.App wasn't signed in. | Sent again by itself at the time shown; Retry only sends it sooner. |
| Sent: in the server's queue · Server checking | Evani.app has it. | It appears on your approvals page. |
| Awaiting your approval | It waits for you on Evani.app (your account, Evani.commons approvals). | Only your Approve makes it live. |
| Live on Evani.app | You approved it. | Nothing. |
| Refused by you on Evani.app | You refused it on the website. | Not sent again, unless your reason asks for a resend. |
| Refused by the server | Evani.app's checks turned it away; its reason is shown. | Not sent again (a refusal from the old server, before 17 Nov, allows one re-send). |
| Failed (with Retry) | Something that doesn't pass by itself; the reason is shown. | Press Retry, or a new round sends it. |
| Evani.app's reference picture couldn't be brought into the project yet | The tab's own fetch of the locked picture failed 3 times (1.5.94: the lock itself is never shown; it is the normal state). | Tried again by itself after a few hours. |
| Own version (not certified) | Not reviewed by a trusted model against the certified prompt and locked picture. | Stays in this project; never sent. |
