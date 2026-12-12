# Historical Phase/Step source-only diagnostic fixtures

These inert `.txt` files are exact local Git preimages for fixed synthetic raw
compiler/diff and auxiliary-panic reader controls. They are never compiled or
executed, supply no mutation kill credit, and do not qualify current source.
The bounded test reader checks SHA-256 before copying bytes into a synthetic
source tree. CI needs neither Git history nor network/compiler access.

Current-source private/include controls still use `private_fixture` and current
checkout bytes; runtime readers, reviewed catalogues and admission guards are
unchanged. Do not pad, relocate or regenerate these historical preimages from
current source to satisfy stale diagnostic coordinates.

| File | Exact local Git revision | Original source | SHA-256 |
| --- | --- | --- | --- |
| phase_plan.rs.txt | 9cbdc249e8cf43aa5399386a8a491d183f3d650d | crates/time-core/src/reference_input/rate_delivery/phase_plan.rs | 7604ff59b5d5247d7f884e797a97c279be9df6618034a1dedd081ca7bc466e8a |
| reference_input.rs.txt | 9cbdc249e8cf43aa5399386a8a491d183f3d650d | crates/time-core/src/reference_input.rs | eb69839d93f1dfd67b403758b880008f54f039de53b9e66de82438c8bb6f4b24 |
| rate_delivery.rs.txt | 9cbdc249e8cf43aa5399386a8a491d183f3d650d | crates/time-core/src/reference_input/rate_delivery.rs | 340662c46849745ce967d783be296e0f1ab38d373883b29644fa9f164ea751d6 |
| adaptive.rs.txt | 9cbdc249e8cf43aa5399386a8a491d183f3d650d | crates/time-core/src/reference_input/rate_delivery/phase_plan/adaptive.rs | e530725ed2b122af12e11f3a01ade69f11fa92547c4a091fc5f86a7cb6544ba0 |
| adaptive_horizon.rs.txt | 9cbdc249e8cf43aa5399386a8a491d183f3d650d | crates/time-core/tests/private/adaptive_horizon.rs | 0e11036470d6c08a9e5de7e881829d587130c10109976b8c15678eb329cab81e |
| adaptive_horizon-expanded.rs.txt | 48aac8d747408684f3f9edefd42e0c45a42aa082 | crates/time-core/tests/private/adaptive_horizon.rs | 40a2ef6e91b4fc546877f26d4db29e59d3712ea0689ed521a58671475b5370ab |
| tool-manifest.json.txt | 9cbdc249e8cf43aa5399386a8a491d183f3d650d | policy/tool-manifest.json | 8a156a5573626d7aebb868f257436306c79c2ff64fa3ee3b9357482363ac007d |

All ten retained raw causal specimen unified-diff preimages were independently
matched line for line to the two corresponding 9cbdc249e8cf43aa5399386a8a491d183f3d650d sources
before these fixtures were frozen. The two adaptive-test versions and adaptive
source match the existing unchanged reviewed source/test/diff hash bindings.

`phase_plan_lifecycle-cbd92ed6.rs.txt` retains `crates/time-core/tests/private/phase_plan_lifecycle.rs`
from `c8e7f38456e5ef430de7cdb0577cce47f66abf1a` for the exact historical reader controls.
SHA-256 `cbd92ed6b3d7cd03dc04689e503916fb6553a5cea0f1ceaa213d14145085c0f5`.

`automatic_correction-4b974d8e.rs.txt` retains `crates/time-core/tests/automatic_correction.rs`
from `c8e7f38456e5ef430de7cdb0577cce47f66abf1a` for the exact historical reader controls.
SHA-256 `4b974d8e7ab18de42bb8041f3ae57e9581384831364feecd8d45b176eec8bcea`.

`step_counter-56465eee.rs.txt` retains `crates/time-core/tests/private/step_counter.rs`
from `1a96b431fe476ca3cbae96f298377a275b92ce63` for the historical
counter diagnostics and imported guard. Grouped evidence requires the
current child and parent.
SHA-256 `56465eeebd228784ab86179606209d1c092d14f6b580e7cb8ba345deb5368f24`.
