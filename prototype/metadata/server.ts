import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { homedir } from "node:os";
import { DatabaseSync } from "node:sqlite";
import { sources, type Source } from "./sources.ts";

const port = 4173;
const dir = import.meta.dirname;
const scansDb = `${homedir()}/Library/Application Support/cat.bernatgene.skbooks.prototype/scans.db`;

type Raw = { url: string; ms: number; fetchedAt: string; body: string; detail?: string };

const digit10 = (nine: string) => {
  const sum = [...nine].reduce((total, d, i) => total + Number(d) * (10 - i), 0);
  const check = (11 - (sum % 11)) % 11;
  return check === 10 ? "X" : String(check);
};
const toIsbn10 = (isbn: string) => isbn.slice(3, 12) + digit10(isbn.slice(3, 12));

// One request at a time per source, to be polite to free services
const queues = new Map<string, Promise<unknown>>();
function queued<T>(id: string, job: () => Promise<T>) {
  const next = (queues.get(id) ?? Promise.resolve()).then(job, job);
  queues.set(id, next);
  return next;
}

async function get({ url, headers }: ReturnType<Source["request"]>) {
  const response = await fetch(url, {
    headers: { "User-Agent": "book-metadata-test/0.1", ...headers },
    signal: AbortSignal.timeout(20000),
  });
  const body = await response.text();
  if (!response.ok) throw new Error(`HTTP ${response.status}: ${body.slice(0, 200)}`);
  return body;
}

async function load(source: Source, isbn: string, refresh: boolean): Promise<Raw> {
  const file = `${dir}/data/${source.id}/${isbn}.json`;
  const saved = refresh ? undefined : await readFile(file, "utf8").catch(() => undefined);
  if (saved) return JSON.parse(saved);

  const request = source.request(isbn);
  const start = performance.now();
  const body = await get(request);
  const next = source.detail?.(body, isbn);
  const detail = next && (await get(next));
  const raw = {
    url: request.url,
    ms: Math.round(performance.now() - start),
    fetchedAt: new Date().toISOString(),
    body,
    detail,
  };
  source.parse(body, detail);
  await mkdir(`${dir}/data/${source.id}`, { recursive: true });
  await writeFile(file, JSON.stringify(raw, null, 1));
  return raw;
}

async function lookup(source: Source, isbn: string, refresh: boolean) {
  const raw = await load(source, isbn, refresh);
  const books = source.parse(raw.body, raw.detail);
  if (books.length || !isbn.startsWith("978")) return { books, ms: raw.ms, raw: `${source.id}/${isbn}` };
  const isbn10 = toIsbn10(isbn);
  const retry = await load(source, isbn10, refresh);
  return {
    books: source.parse(retry.body, retry.detail),
    ms: raw.ms + retry.ms,
    raw: `${source.id}/${isbn10}`,
    viaIsbn10: true,
  };
}

function scannedIsbns() {
  const db = new DatabaseSync(scansDb, { readOnly: true });
  try {
    return db.prepare("SELECT code FROM scans GROUP BY code ORDER BY max(id) DESC").all().map((r) => r.code);
  } finally {
    db.close();
  }
}

async function handle(url: URL): Promise<{ type: string; body: string }> {
  const json = (value: unknown) => ({ type: "application/json", body: JSON.stringify(value) });
  const [, route, id, isbn] = url.pathname.split("/");
  if (url.pathname === "/") return { type: "text/html", body: await readFile(`${dir}/index.html`, "utf8") };
  if (route === "books") {
    const pretend = JSON.parse(await readFile(`${dir}/pretend.json`, "utf8")).map((b: any) => b.isbn);
    return json({ isbns: [...new Set([...scannedIsbns(), ...pretend])], pretend, sources: sources.map(({ id, name }) => ({ id, name })) });
  }

  const source = sources.find((s) => s.id === id);
  if (!source || !/^\d{9}[\dX]$|^\d{13}$/.test(isbn ?? "")) throw new Error("not found");
  if (route === "raw") {
    const raw: Raw = JSON.parse(await readFile(`${dir}/data/${id}/${isbn}.json`, "utf8"));
    return { type: "text/plain", body: `${raw.url}\n${raw.fetchedAt}, ${raw.ms} ms\n\n${raw.body}\n\n${raw.detail ?? ""}` };
  }
  if (route !== "lookup") throw new Error("not found");
  const refresh = url.searchParams.has("refresh");
  return json(
    await queued(id, () => lookup(source, isbn, refresh)).catch((e) => ({ error: String(e.cause ?? e) })),
  );
}

createServer(async (request, response) => {
  try {
    const { type, body } = await handle(new URL(request.url!, `http://localhost:${port}`));
    response.writeHead(200, { "Content-Type": `${type}; charset=utf-8` }).end(body);
  } catch (e) {
    response.writeHead(500, { "Content-Type": "text/plain" }).end(String(e));
  }
}).listen(port, "127.0.0.1", () => console.log(`http://localhost:${port}`));
