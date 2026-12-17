# Isles world schema v1

The Rust types and validation functions in `crates/evani-world-engram/src` are authoritative. A complete portable example lives in `tools/engram/examples/high-orchard.json`. UTF-8 JSON uses metres on right-handed XYZ axes with Y up. Root properties are required except for defaulted detail settings and the optional crossing inlet. Unknown typed fields are rejected.

| Field | Type or range | Meaning |
| --- | --- | --- |
| schema_version | 1 | Version 0 migrates to v1 with empty detail settings |
| name | 1 to 100 UTF-8 bytes | Display identity |
| style | WK01, WK04, WK08, WK14, WK22 in these apps | Must match the compiled look |
| seed | u32 | Stable input to named random streams |
| river.center, width, drift | −9…−5, 6…12, −0.25…0.25 | X centre, width and lateral drift per metre |
| crossing_inlet | Optional 7…16.95 | South bank of the jumping pool, in metres along Z. The default is 16.95. |
| bridge.family | arch or truss | Shared structure and walk profile |
| bridge.width, rise, bays | 1.6…3.2, 0.25…1.2, integer 3…12 | Deck width, arch rise and structural divisions |
| relief, density | 0.65…1.35, 0.25…1.6 | Height and planting multipliers |
| buildings | Up to 40 houses | Each has unique ASCII alphanumeric or hyphen id, form, at [x,z], width 2.5…9 |
| form | cottage, shop, tower | One, two or three tiers |
| detail | Object | landscape, road, crossing, town in 0…3. harmonize is boolean |

The current building generator supports the settlement terrace. Its footprint must stay within x 3.5…23 with centre z 26…40. The back row beyond z 36.5 must also stay east of x 11 to clear the ridge. Collision tests exclude the traveller's spawn and overlapping 3.4 m deep wall footprints. Roof overhangs, roof-to-roof clearance, stall clearance and the tree canopy are outside this check. Validate the result in play.

A query payload is a full definition. Use the host CLI to merge a one-level override. A style swap requires the destination executable. Arbitrary names in the wider style catalogue do not create a working engine.
