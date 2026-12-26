"use strict";
/* Evani.commons: THE trusted-model allowlist. The one place it is written; edit only the JSON object below (strict JSON: double quotes,
   no trailing commas, no comments inside it).

   The owner (Chris, 2026-11-17): "have the app authenticate through trusted helpers, with the AI worker. ... Anthropic, OpenAI, they are
   trusted providers. As long as we're using the frontier models, then we trust the result, and we must use the reference images" and
   "only people with the trusted models can work on the certified [Evani.commons items]. However, they can still do their own versions with
   their own button".

   A round is CERTIFIED (it may go to Evani.app for the owner's approval as a version of a catalogue item) only when the model that
   REVIEWED it (the reviewer helper) is on this list, as the tab's own record of the helper it started says (never a name a helper or a
   page typed), whoever authored it (tab 1.5.89, the owner: "It doesn't matter who builds the model. It's that at least those models are
   reviewed by these ones that we identify"; the author's model is recorded, never required), and it was scored against the item's
   certified reference prompt and locked reference image (both Evani.app's). Anything else is an "own version": it stays local. Nothing is ever published without the owner's
   approval on the website; this list never approves anything.

   models[]: provider ("anthropic" | "openai"), family (the model's family word, lower case), name (plain words), min (the lowest
   trusted version, "major.minor"; "" = every version of that family).

   Read by: the tab (certify.js, autosend.js trustOf), cargo xtask commons export (tools/xtask/src/commons_trust.rs reads this file when
   it runs) and the tests. docs/EVANI_COMMONS.md section 4, DECISIONS.md "Trusted models replace server scoring". */
const EVANI_TRUSTED_MODELS = {
  "version": 1,
  "models": [
    { "provider": "anthropic", "family": "opus", "name": "Claude Opus", "min": "5.5" },
    { "provider": "anthropic", "family": "fable", "name": "Claude Fable", "min": "5.1" },
    { "provider": "openai", "family": "sol", "name": "OpenAI Sol", "min": "6.1" },
    { "provider": "openai", "family": "astra", "name": "OpenAI Astra", "min": "" }
  ]
};

if (typeof module === "object" && module && module.exports) module.exports = { EVANI_TRUSTED_MODELS };
