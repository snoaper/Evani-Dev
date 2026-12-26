// Use the same catalogue, style names and prompt functions as the public tab,
// without starting the desktop UI, a helper or a network connection.
import { readFileSync, realpathSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const here = fileURLToPath(import.meta.url);
const root = resolve(dirname(here), "../../..");

export function loadTab(minName = 0) {
  const read = file => readFileSync(join(root, "tools/evani-commons-tab", file), "utf8");
  const registry = vm.runInNewContext(read("evani-styles.js") + "\n({EVANI_STYLES, evaniStyleOf, evaniPromptWord})");
  const context = vm.createContext({
    window: {},
    ...registry,
    evaniPromptWord: id => registry.evaniPromptWord(id).padEnd(minName, "x"),
  });
  for (const file of ["data.js", "classes.js", "refclass.js", "as1.js"]) {
    vm.runInContext(read(file), context, { filename: file });
  }
  // The desktop tab refreshes its bundled catalogue from the project.
  const lib = JSON.parse(readFileSync(join(root, "catalog/procedural/library.json"), "utf8"));
  context.window.ASDATA.procedural = lib.categories.map(c => [c.id, c.name, c.assets.map(x => x.name).join("|")]);
  return vm.runInContext("applyCatalog(); ({ STYLES, PROC, MAT, refPrompt, stagingOf })", context);
}

if (process.argv[1] && realpathSync(process.argv[1]) === here) {
  const [flag, key] = process.argv.slice(2);
  const [c, n] = (key || "").split("|");
  if (flag !== "--show" || !c || !n) throw new Error('Expected --show "category|name"');
  const tab = loadTab();
  const k = { t: "Procedure", c, n, style: "photoreal" };
  if (!tab.stagingOf(k)) throw new Error(key + " has no staging in the catalogue");
  console.log(JSON.stringify({ prompt: tab.refPrompt(k) }));
}
