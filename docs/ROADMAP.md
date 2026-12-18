[Master guide](MASTER-GUIDE.md) / [Operator reference](machines.md)

# Roadmap · Yol haritası

The release sequence follows acceptance evidence. An implementation in a review branch is not a published release.

| Phase | Scope / Kapsam | Exit evidence / Kabul koşulu |
| --- | --- | --- |
| 0.7 · baseline | Operator handoffs, inbox, waits and recovery | Keep journal and focus tests green. Operatör onayı olmadan hedef görev değişmemeli. |
| 0.8 · machine desk | Live multi-server desk, SSH route, task proposal, roster visibility, user install | Two real tmux servers can share pane IDs. Bir sunucu kopunca diğeri çalışmalı. The receiving operator explicitly accepts a pending title. |
| Network validation | Separate Linux machines, then macOS, SSH route loss and recovery | Prove the selected host receives input exactly once. Gerçek ağda bağlantı kesintisi ve yanlış hedef testleri kayda geçmeli. |
| Transport integration | Optional, independently versioned transport and roster adapters | Map a machine identity to an approved endpoint without trusting display labels. Taşıma yöntemi değişse de hedef kimliği ve izin sınırı korunmalı. |
| Usability and packaging | Clean installation on a fresh account, accessibility and upgrade path | Measure time to a working first session. Kullanıcı başka bir programın dosyasını değiştirmeden kurulumu tamamlayabilmeli. |
| 0.9 · personal desktop | [Flow](flow.md), interactive threads, explicit start, alerts, review and bounded inventory | [Duplicate-delivery check](competition.md#local-contention-trial), private tmux scenarios, [network trial](competition.md#two-computer-trial) |
| Separate integration · mobile | A separate companion for operator decisions | Test on a physical phone after the host workflow is stable. Telefon aşaması canlı masaüstü doğrulamasından sonra. |

## Coordination milestones · Görev akışı

| Increment | Owner of the decision | Exit check |
| --- | --- | --- |
| A01–A03 · Observe | Operator | Resolve the provider and state independently. Boşta görünen adayın güncel, yetkili ve uygun olduğunu doğrula. |
| A04–A06 · Deliver | Recipient | Separate recorded, seen, accepted and started. Gelen kutusuna düşen görevi başlamış sayma. |
| A07–A10 · Verify | Reviewer | Report a stall once and return a verifiable outcome to the origin. Soruyu, yanıtı ve sonucu doğru işe bağla. |
| A11–A12 · Automate later | Operator | Opt in, limit each attempt to one worker and keep a stop control. Telefon aşamasını ayrıca doğrula. |

See the [prioritized backlog](BACKLOG.md) for the state model, usability fixes and exact tests.

## Current evidence · Bugünkü kanıt

The desktop candidate combines [coordinated work](flow.md) with the [machine desk](machines.md). It passed two-computer Linux application recovery and local duplicate-delivery checks. The opt-in action is restricted to inventory. Persistent cloud agents, company policy engines and a phone client are outside the desktop scope.

**Next validation** · Repeat a lost reply with simultaneous writers on independent hosts. Interrupt work at each boundary, check recovery on macOS, and run the [matched timing protocol](competition.md#how-to-measure-a-lead). The [backlog](BACKLOG.md) identifies which checks still need field evidence.

## Comparison policy · Puanlama

Preserve the [historical matrix](comparison-archive.md). The [desktop comparison](competition.md) uses the same checks without mobile interaction for all products. Re-score only on reproducible evidence. Measure time, missed notifications, incorrect focus and recovery separately before claiming an advantage.
