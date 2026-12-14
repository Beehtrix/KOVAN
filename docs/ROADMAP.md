[Master guide](MASTER-GUIDE.md) / [Operator reference](machines.md)

# Roadmap · Yol haritası

The release sequence follows acceptance evidence. An implementation in a review branch is not a published release.

| Phase | Scope / Kapsam | Exit evidence / Kabul koşulu |
| --- | --- | --- |
| 0.7 · baseline | Operator handoffs, inbox, waits and recovery | Keep journal and focus tests green. Operatör onayı olmadan hedef görev değişmemeli. |
| 0.8 · candidate | Live multi-server desk, SSH route, task proposal, roster visibility, user install | Two real tmux servers can share pane IDs. Bir sunucu kopunca diğeri çalışmalı. The receiving operator explicitly accepts a pending title. |
| Network validation | Separate Linux machines, then macOS, SSH route loss and recovery | Prove the selected host receives input exactly once. Gerçek ağda bağlantı kesintisi ve yanlış hedef testleri kayda geçmeli. |
| Transport integration | Optional, independently versioned transport and roster adapters | Map a machine identity to an approved endpoint without trusting display labels. Taşıma yöntemi değişse de hedef kimliği ve izin sınırı korunmalı. |
| Usability and packaging | Clean installation on a fresh account, accessibility and upgrade path | Measure time to a working first session. Kullanıcı başka bir programın dosyasını değiştirmeden kurulumu tamamlayabilmeli. |
| Later · mobile | A separate companion for operator decisions | Test on a physical phone after the host workflow is stable. Telefon aşaması canlı masaüstü doğrulamasından sonra. |

## Coordination milestones · Görev akışı

| Increment | Owner of the decision | Exit check |
| --- | --- | --- |
| A01–A03 · Observe | Operator | Resolve the provider and state independently. Boşta görünen adayın güncel, yetkili ve uygun olduğunu doğrula. |
| A04–A06 · Deliver | Recipient | Separate recorded, seen, accepted and started. Gelen kutusuna düşen görevi başlamış sayma. |
| A07–A10 · Verify | Reviewer | Report a stall once and return a verifiable outcome to the origin. Soruyu, yanıtı ve sonucu doğru işe bağla. |
| A11–A12 · Automate later | Operator | Opt in, limit each attempt to one worker and keep a stop control. Telefon aşamasını ayrıca doğrula. |

See the [prioritized backlog](BACKLOG.md) for the state model, usability fixes and exact tests.

## Current evidence · Bugünkü kanıt

The operator can move between independent local tmux servers in a single desk and propose a task to a different server. The SSH client path is implemented. Network and cross-platform acceptance remain open. Optional roster data is read-only.

Aynı makinedeki iki bağımsız sunucuda geçiş ve görev devri sınandı. Ayrı fiziksel makinelerde ağ doğrulaması gerekiyor. Salt okunur ekip listesi, komut gönderme izni vermez. Statik HTML raporu telefon uygulaması sayılmaz.

## Comparison policy · Puanlama

Keep the baseline in [comparison.md](comparison.md). Re-score a capability only after recording its acceptance evidence. For 0.8 distinguish same-host multi-server coverage from cross-machine proof. A named connection, an exported file or a successful metadata read alone cannot establish interactive remote management.

Her sürümde kaynağı, test ortamını, deneme sayısını ve başarısız adımları belirtin. Yeni bir bağlantı yöntemi, aynı işlev için ikinci puan kazandırmaz. Üstünlük iddiası için aynı görevlerde hız, doğruluk ve kurtarma sonuçlarını karşılaştırın.
