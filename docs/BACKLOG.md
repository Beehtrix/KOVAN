[Roadmap](ROADMAP.md) / [Master guide](MASTER-GUIDE.md) / [Testing](testing.md)

# Agent coordination backlog · Ajan iş listesi

**Goal** · A person should know who received a task, whether work began, what needs a decision and where to find the result.

**Örnek** · Birine not bırakmak, o kişinin notu okuduğunu ya da işe başladığını göstermez. KOVAN her adımı ayrı kanıtla göstermeli. Bir ajan yalnızca boşta göründüğü için kendisine görev gönderilmemeli.

## What exists now

The 0.8 candidate can observe eligible agent panes, show an optional read-only roster, record a proposal, return a destination receipt and let an operator accept or cancel it. Accepting copies a title. The sender does not yet get a live conversation, automatic wake-up, proof of work or a result notification.

**Field report.** In one 15-pane sample the detector identified seven Claude panes as idle and left eight Codex panes unknown. Two inbox entries were observed, with zero confirmed replies at the time. These observations motivated the backlog. They are not a general accuracy study.

## Priority and acceptance

P0 protects identity and delivery. P1 closes the work loop. P2 adds automation after the underlying evidence is reliable. Status describes this candidate, not a production deployment.

| ID | Priority and status | Deliverable | Required evidence |
| --- | --- | --- | --- |
| A01 | P0 · candidate | Recognize Codex under a foreground Bash → Node wrapper and detect the compact empty composer | Reproduce the missing provider and the footer mismatch separately. Reject background children, PID changes, ambiguous siblings, drafts and queued input. Preserve working and approval signals. |
| A02 | P0 · open | Fresh state with timestamp, source and age | Show a real working → idle transition and measure its delay. Disconnect the source and mark it stale. Never infer a successful task from idle. |
| A03 | P0 · open | Find eligible idle agents | Match capability, project, permission, fresh idle evidence and unclaimed capacity. Exclude unknown, blocked, offline and queued seats. With no match, leave the task waiting. |
| A04 | P0 · partial | Deliver a request once and record a receipt | Existing journal deduplication covers identical retries. Test simultaneous duplicate requests and a lost reply across independent hosts. Expose refused, unconfirmed and recorded separately. |
| A05 | P0 · open | Notify the intended recipient | Add an unread badge, a jump action and an explicit seen receipt. Check reconnect, quiet hours and repeat delivery. Reading a list must not acknowledge it. |
| A06 | P0 · open | Confirm ownership and actual start | Keep operator acceptance distinct from a worker acknowledgement. Require the assigned worker to return a task ID, attempt ID and a start event. Ignore unrelated terminal activity and stale acknowledgements. |
| A07 | P1 · open | Detect a stall or decision request | A prompt opens one actionable alert. An expired heartbeat marks progress unconfirmed. A slow job with a fresh heartbeat stays running. Retry only after a human decision. |
| A08 | P1 · open | Report the result to the origin | Attach status, summary, evidence reference and attempt ID. Deliver once across reconnect. Preserve failure, cancellation and partial evidence. A reviewer closes the task. |
| A09 | P1 · open | Two-way task conversation | Link questions and replies to the request, preserve ordering and unread state, and prevent cross-project delivery. Keep raw terminal transcripts out by default. |
| A10 | P1 · open | Validate the transport on two computers | Verify same-number panes, stale identities, link interruption, reconnection and independent operation. Keep roster data separate from authority to execute. |
| A11 | P2 · deferred | Opt-in dispatch and wake-up | Require explicit enrollment, allowed actions, a lease and a stop control. Prove at most one worker starts each attempt. A busy worker keeps its existing input. No blind terminal typing. |
| A12 | P2 · deferred | Mobile interaction | Wait for the desktop workflow and transport tests. Confirm delivery and cancellation on a physical device. |
| U01 | P1 · open | Make the sidebar easier to follow | Distinguish cursor and actual focus, fit help at 26 columns, clarify Enter and Tab, and label reset accurately. Test keyboard, click and inherited SSH environments. |

## Proposed task lifecycle · Önerilen görev akışı

| Event | Operator label | Evidence |
| --- | --- | --- |
| Proposed | Teklif hazır | Local proposal with destination and scope |
| Recorded | Gelen kutusuna ulaştı | Destination returned the matching record ID |
| Seen | Görüldü | Explicit recipient acknowledgement |
| Accepted | İş üstlenildi | Named worker accepted this attempt |
| Started | İş başladı | Worker start event tied to the same attempt |
| Needs input | Karar bekliyor | Task-specific question or approval prompt |
| Progress uncertain | İlerleme doğrulanamadı | Heartbeat deadline passed, with last known time |
| Result available | Sonuç geldi | Worker outcome and evidence reference reached the origin |
| Verified | Kontrol edildi | Independent review of the exact submitted result |

Declined, cancelled and failed are distinct outcomes. Cancellation after a start is a request until the worker confirms it. Timing out does not imply cancellation. If a result arrives after cancellation, preserve it against its original attempt without reopening or assigning another task.

## Release order

1. **Observe / İzle** — A01–A03. Compare independent labels and state transitions in a disposable session before recommending a worker.
2. **Deliver / Ulaştır** — A04–A06. Demonstrate a recorded request with no response, then a separate acknowledgement and start. Include a rejected duplicate.
3. **Close the loop / Sonucu izle** — A07–A10 and U01. Exercise failure, disconnect, a human answer and a delivered result across two hosts.
4. **Automate / Otomatikleştir** — A11 after operator opt-in. A12 follows desktop validation.

Track provider recognition and state correctness separately. Report confusion counts by provider, unknown rate, event latency (median and p95), duplicate starts, wrong destinations, jobs without acknowledged results and reconnect time. Every figure needs the sample size and a reference observation. Never use API consumption or number of running agents as a success metric.
