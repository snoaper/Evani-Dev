# Procedural architecture in the isles

`Definition::crossing()` takes its span from the river mapping and uses the bridge family to produce a walk surface, member endpoints, braces and rail supports. Anchors remain stable for a family-only change. The truss deck is level and uses diagonal web members. The arch deck follows a parabola with a user-controlled rise. The renderer assigns materials separately. Collision currently follows the deck height and width. Rail collision and structural loading are outside the pilot.

A house has a centre, width, ID and form. The housing interpreter derives tiers, openings, entrance and roof. The Bright Toon builder uses glazed shells and separately capped upper volumes. The gallery builder creates timber framing, stepped gables or inclined roof planes and street lighting. Test changing a cottage to a tower in High Orchard before adding more houses.

The pilot deliberately limits building footprints to the settlement terrace until terrain-aware foundations and access checks are available. The decorative buildings have no furnished interiors or wall collision. A new arbitrary settlement, a navigable lighthouse, a harbour or a suspension bridge would require new capabilities.
