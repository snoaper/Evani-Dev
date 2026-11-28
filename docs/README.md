# Evani.Dev documentation: where to find things

Evani.Dev runs on its own: no account, key, service, registration or upload is needed to
make, check, run or ship a game. Evani.App and the Evani.app library are optional
integrations, documented separately below.

| # | You want to | Read |
|---|---|---|
| 1 | Know what the engine is and make a first game | [../README.md](../README.md) (`cargo xtask new-game <id>`, or `--app-dir <folder>` for a game in its own folder) |
| 2 | Build a game: kits, looks, `evani.toml` | [KIT_PROCESS.md](KIT_PROCESS.md), README "evani.toml", [CONTENT.md](CONTENT.md) |
| 3 | Turn modules and features on and off | README "evani.toml", [PROCEDURAL.md](PROCEDURAL.md), [GROUND_TEXTURES.md](GROUND_TEXTURES.md), [GAME_PASSES.md](GAME_PASSES.md), [UI_LAYOUT.md](UI_LAYOUT.md), [DESTRUCTION.md](DESTRUCTION.md) |
| 4 | Tune a running game live | [LIVE_API.md](LIVE_API.md), [LIVE_TUNING.md](LIVE_TUNING.md) |
| 5 | Pass the checks | [AI_GUIDANCE.md](AI_GUIDANCE.md) (`cargo xtask check`), [GEOCHECK.md](GEOCHECK.md), [SMOOTHNESS.md](SMOOTHNESS.md) |
| 6 | Bring in models and assets | [MODEL_FORMAT.md](MODEL_FORMAT.md), [MODEL_API.md](MODEL_API.md), [EVANI_MODEL.md](EVANI_MODEL.md), [stage3/source-models.md](stage3/source-models.md) |
| 7 | Make an online game | [NET_SYNC.md](NET_SYNC.md), [NET_BRIDGE_GUIDE.md](NET_BRIDGE_GUIDE.md) |
| 8 | Ship it anywhere (standalone export) | [PUBLISHING.md](PUBLISHING.md) "Standalone export", [PLAYGROUNDS.md](PLAYGROUNDS.md), [SCENES.md](SCENES.md) |
| 9 | Use the optional Evani.App integration | [ENGINE_PACK.md](ENGINE_PACK.md), [PUBLISHING.md](PUBLISHING.md) "The Evani.app library", [EVANI_COMMONS.md](EVANI_COMMONS.md), [EVANI_MODEL_TAB.md](EVANI_MODEL_TAB.md), [live-code-tab.md](live-code-tab.md), [ASSET_STUDIO_GUIDE.md](ASSET_STUDIO_GUIDE.md), [studio/](studio/) |
| 10 | Check licences | [LICENSING.md](LICENSING.md), [../THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md), [../LICENSE](../LICENSE) |

Design records and plans (history, kept for reference): [SPEC-M1.md](SPEC-M1.md),
[FOUNDATION_PROMPT.md](FOUNDATION_PROMPT.md), [M1-ACCEPTANCE.md](M1-ACCEPTANCE.md),
[STAGE3_PLAN.md](STAGE3_PLAN.md), [STAGE4_SIZE_TARGETS.md](STAGE4_SIZE_TARGETS.md),
[STAGE5_DUPLICATION_AUDIT.md](STAGE5_DUPLICATION_AUDIT.md), [MODELGEN_PLAN.md](MODELGEN_PLAN.md),
[NET_BUILD_PLAN.md](NET_BUILD_PLAN.md), [NET_AUTHORITY_PLAN.md](NET_AUTHORITY_PLAN.md),
[HEXAGON_PLAN.md](HEXAGON_PLAN.md), [EVANI_MODEL_BRIEF.md](EVANI_MODEL_BRIEF.md),
[UPSCALING.md](UPSCALING.md), [VR_STATUS.md](VR_STATUS.md), [materials/](materials/),
[CHIMPDUTY_INTAKE.md](CHIMPDUTY_INTAKE.md), [PLATEAU_AB.md](PLATEAU_AB.md).
Kit playbooks: [playbooks/](playbooks/). Complete example games outside the engine: the
Evani.Dev-examples repository.
