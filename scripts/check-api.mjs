// Node 18+. Use --cache DIR for an offline snapshot (index.html and
// api_folders_get-folders.html etc.). Otherwise fetch public reference pages.
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { parseArgs } from "node:util";

const root = "https://yandex.ru/dev/yandex-360/mail/ru/";
const { values: { cache } } = parseArgs({ options: { cache: { type: "string" } } });

async function page(slug) {
  if (cache !== undefined) {
    const name = (slug || "index").replaceAll("/", "_") + ".html";
    return readFile(join(cache, name), "utf8");
  }
  const response = await fetch(root + slug, { signal: AbortSignal.timeout(30000) });
  if (!response.ok) throw new Error("HTTP " + response.status);
  return response.text();
}

function properties(request, section) {
  const html = request.split('<h3 id="' + section + '">')[1];
  if (html === undefined) return { keys: [], required: [] };
  // Later tables describe alternatives or nested types, not top-level keys.
  const table = html.split("<h3")[0].match(/<table\b[^>]*>(.*?)<\/table>/s)?.[1];
  const keys = [], required = [];
  for (const [, classes, name] of (table ?? "").matchAll(/<em class="([^"]*\bjson-schema-property\b[^"]*)">([^<]+)<\/em>/g)) {
    keys.push(name);
    if (classes.includes("json-schema-required")) required.push(name);
  }
  if (!keys.length) throw new Error("cannot parse " + section + " table");
  return { keys, required };
}

function parsePage(html) {
  const request = html.match(/<div class="openapi">(.*?)<h2 id="responses">/s)?.[1];
  if (!request) throw new Error("missing OpenAPI request or response section");
  const scope = request.match(/>(mail:[\w.]+)<\/code>/)?.[1];
  const method = request.match(/class="openapi__method">([A-Z]+)</)?.[1];
  const path = request.match(/>https:\/\/cloud-api\.yandex\.net(\/v1\/mail[^\s<]*)/)?.[1];
  if (!scope || !method || !path) throw new Error("cannot parse scope, method or path");
  const query = properties(request, "query-parameters");
  const headers = properties(request, "headers");
  const body = properties(request, "body");
  return {
    scope, method, path, write: method !== "GET",
    query: query.keys, required_query: query.required,
    headers: headers.keys, required_headers: headers.required,
    body: body.keys, required_body: body.required,
  };
}

function normalize(value) {
  return JSON.stringify(Array.isArray(value) ? [...value].sort() : value);
}

async function check() {
  const catalog = JSON.parse(await readFile(new URL("../src/operations.json", import.meta.url), "utf8"));
  const index = await page("");
  const pages = new Set();
  for (const [, slug] of index.matchAll(/"href"\s*:\s*"ru\/(api\/[^"]+)"/g)) {
    if (slug.endsWith("/")) continue;
    if (!/^api\/[\w/-]+$/.test(slug)) throw new Error("unexpected documentation link " + slug);
    pages.add(slug);
  }
  if (!pages.size) throw new Error("no operations found in documentation index");

  const issues = [];
  const byUrl = new Map();
  for (const op of catalog) {
    if (byUrl.has(op.docs)) issues.push("duplicate documentation URL " + op.docs);
    byUrl.set(op.docs, op);
  }
  for (const slug of pages) {
    const op = byUrl.get(root + slug);
    if (!op) {
      issues.push("missing operation for " + slug);
      continue;
    }
    byUrl.delete(op.docs);
    try {
      const expected = parsePage(await page(slug));
      for (const [field, value] of Object.entries(expected)) {
        const fallback = Array.isArray(value) ? [] : field === "write" ? false : undefined;
        const actual = Object.hasOwn(op, field) ? op[field] : fallback;
        if (normalize(actual) !== normalize(value)) {
          issues.push(op.command + " " + field + ": expected " + normalize(value) + ", got " + normalize(actual));
        }
      }
    } catch (error) {
      issues.push(slug + ": " + error.message);
    }
  }
  for (const url of byUrl.keys()) issues.push("extra catalog URL " + url);
  if (issues.length) throw new Error(issues.join("\n"));
  console.log("Verified " + pages.size + " Yandex Mail operations against the API reference.");
}

check().catch(error => {
  console.error(error.message);
  process.exitCode = 1;
});
