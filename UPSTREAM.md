# Upstream motorlar — başlangıç sabitlemesi

2027-01-01 tarihinde GitHub API üzerinden depoların main HEAD'leri ve Cargo manifestleri okundu. Aşağıdakiler aday entegrasyon revizyonlarıdır; derlenebilirlik ve API uyumluluğu henüz test edilmemiştir.

| Motor | Kaynak | Revizyon | Manifest / rol |
|---|---|---|---|
| Sculta | https://github.com/wrong-nebula/sculta | `36d0cfe89252ebdfd3bd8918f3783af2e897d275` | 0.6.0, MIT, Rust 1.82+, sculta-core/lang/cli/wasm; modelleme |
| RootCause | https://github.com/wrong-nebula/rootcause | `3c993c50bb1ac86576d937660b1fc7a65131b9a1` | 0.1.0, MIT, terrain/flora/atmo/export; parametrik doğa |
| BoneDry | https://github.com/wrong-nebula/bonedry | `d9e347466d24891163e0ead9c23fe6a5d262b4a3` | 0.2.0, MIT OR Apache-2.0, core/bind/solve/motion/export; rig/pose |
| Clipen | https://github.com/wrong-nebula/clipen | `c9d92b14ae34c35ffd7d5f10842fd93a5d9d482a` | 0.6.0, MIT OR Apache-2.0, Rust 1.81+, geom/scene/dsl/render/export; 2D/SVG |
| Jolteon | https://github.com/wrong-nebula/jolteon | `69f0825a118a519257e09b38261cd80d39f4ec34` | 0.1.0, MIT, ir/cpu/cli/wasm/gpu; ortak headless render adayı |
| Hullyeah | https://github.com/wrong-nebula/hullyeah | `8f1f97c746dcc5f4b2a5a5c859e2705a7d86d4ec` | 0.4.0, MIT OR Apache-2.0, core/lang/cli/wasm; mesh onarım/LOD |
| Planner | https://github.com/wrong-nebula/planner | `f167f36f7fb47bd607c7d8f870a0a46c51f51986` | kökte Cargo.toml yok; entegrasyon referansı, Rust crate varsayma |

Öncelik Sculta + Jolteon: önce gerçek CLI ve bir ortak kamera ile test, sonra RootCause ve Clipen, BoneDry, gerektiğinde Hullyeah. Planner'ı zorunlu runtime bağımlılığı yapma; belgeleri incele. Her modülün LICENSE ve bağımlılıklarını ayrıca doğrula. Upstream dil ve API'leri mümkün olduğunca koru; Lua yalnız koordinasyon katmanı. Doğrudan crate, ayrı CLI süreçleri veya veri adaptörü seçimi çalışır deneyle belirlenir. Ortak koordinat dönüşümü, birim, normal, renk uzayı ve kamera sözleşmesi açık olmalı. GLB ara format veya önbellek olabilir, ana parametrik kaynak değildir.
