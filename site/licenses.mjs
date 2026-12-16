// Include the copyright notices for the editor packages in the static site.
import {readFile, writeFile} from "node:fs/promises";
const local = file => new URL(file, import.meta.url);
const {packages} = JSON.parse(await readFile(local("package-lock.json"), "utf8"));
const notices = [];
for (const [path, pkg] of Object.entries(packages)) {
  if (!path || pkg.dev) continue;
  const license = await readFile(local(path + "/LICENSE"), "utf8");
  notices.push(path.slice("node_modules/".length) + " " + pkg.version + "\n\n" + license);
}
await writeFile(local("content/assets/editor-licenses.txt"), notices.join("\n\n"));
