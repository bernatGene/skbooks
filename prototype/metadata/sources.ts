export type Book = {
  title?: string;
  subtitle?: string;
  authors?: string[];
  contributors?: string[];
  publisher?: string;
  date?: string;
  language?: string;
  originalLanguage?: string;
  originalTitle?: string;
  pages?: string;
  series?: string;
  subjects?: string[];
  description?: string;
  cover?: string;
  isbns?: string[];
};

type Request = { url: string; headers?: Record<string, string> };

export type Source = {
  id: string;
  name: string;
  request: (isbn: string) => Request;
  // Optional second request, for sources whose ISBN search returns incomplete records
  detail?: (body: string, isbn: string) => Request | undefined;
  parse: (body: string, detail?: string) => Book[];
};

type Marc = { control: Record<string, string>; fields: { tag: string; subs: [string, string][] }[] };

const entities: Record<string, string> = { amp: "&", lt: "<", gt: ">", quot: '"', apos: "'" };
const unescape = (s: string) =>
  s.replace(/&(#x?[\da-f]+|\w+);/gi, (all, e) =>
    e[0] !== "#"
      ? (entities[e] ?? all)
      : String.fromCodePoint(/^#x/i.test(e) ? parseInt(e.slice(2), 16) : Number(e.slice(1))),
  );

// Works for MARC21 and UNIMARC, with any namespace prefix
function marcXml(body: string): Marc[] {
  const xml = body.replace(/<(\/?)[\w-]+:/g, "<$1");
  if (/<diagnostic[\s>]/.test(xml)) throw new Error(/<message>([^<]*)/.exec(xml)?.[1] ?? "SRU error");
  if (!/<searchRetrieveResponse/.test(xml)) throw new Error("not an SRU response");
  return [...xml.matchAll(/<record(?=[\s>])(?:(?!<record[\s>]).)*?<\/record>/gs)].map(([record]) => ({
    control: Object.fromEntries(
      [...record.matchAll(/<controlfield[^>]*tag="(\w+)"[^>]*>([^<]*)/g)].map((m) => [m[1], unescape(m[2])]),
    ),
    fields: [...record.matchAll(/<datafield[^>]*tag="(\w+)"[^>]*>(.*?)<\/datafield>/gs)].map((m) => ({
      tag: m[1],
      subs: [...m[2].matchAll(/<subfield[^>]*code="(.)"[^>]*>([^<]*)/g)].map((s): [string, string] => [
        s[1],
        unescape(s[2]),
      ]),
    })),
  }));
}

// Drops the control characters or << >> marking non-sorting articles, and ISBD punctuation
const clean = (s?: string) =>
  s
    ?.replace(/[\u0080-\u009f]|<<|>>/g, "")
    .replace(/\s+/g, " ")
    .replace(/^[\s\[]+|[\s/:;,=\]]+$/g, "") || undefined;

function reader(marc: Marc) {
  const all = (tags: string, codes: string, separator = " ") =>
    marc.fields
      .filter((f) => tags.split(" ").includes(f.tag))
      .map((f) =>
        clean(
          f.subs
            .filter(([c]) => codes.includes(c))
            .map(([, v]) => v)
            .join(separator),
        ),
      )
      .filter((v) => v !== undefined);
  return { all, one: (tags: string, codes: string) => all(tags, codes)[0] };
}

const unique = (list: string[]) => [...new Set(list)];

function marc21(marc: Marc): Book {
  const { all, one } = reader(marc);
  return {
    title: one("245", "anp"),
    subtitle: one("245", "b"),
    authors: all("100 110", "a"),
    contributors: unique(all("700", "ae4", " | ")),
    publisher: one("264 260", "b"),
    date: one("264 260", "c"),
    language: one("041", "a") ?? marc.control["008"]?.slice(35, 38),
    originalLanguage: one("041", "h"),
    originalTitle: one("240", "a") ?? one("765", "t"),
    pages: one("300", "a"),
    series: one("490 830", "av"),
    subjects: unique(all("600 650 651 653 655", "avxyz", " - ")),
    description: one("520", "a"),
    isbns: all("020", "a"),
  };
}

function unimarc(marc: Marc): Book {
  const { all, one } = reader(marc);
  return {
    title: one("200", "a"),
    subtitle: one("200", "e"),
    authors: all("700 710", "ab", ", "),
    contributors: all("701 702", "ab4", ", "),
    publisher: one("214 210", "c"),
    date: one("214 210", "d"),
    language: one("101", "a"),
    originalLanguage: one("101", "c"),
    originalTitle: one("454 500", "ta"),
    pages: one("215", "a"),
    series: one("225 410", "atv"),
    subjects: unique(all("600 606 607 608", "axyz", " - ")),
    description: one("330", "a"),
    isbns: all("010", "a"),
  };
}

const alma = (host: string, institution: string) => (isbn: string) => ({
  url: `https://${host}/view/sru/${institution}?version=1.2&operation=searchRetrieve&recordSchema=marcxml&maximumRecords=10&query=alma.isbn=${isbn}`,
});
const parseMarc21 = (body: string) => marcXml(body).map(marc21);

// Undocumented: the ISBN search is an HTML page, but its record view loads JSON
const cobiss = (id: string, name: string, country: string): Source => ({
  id,
  name,
  request: (isbn) => ({
    url: `https://plus-legacy.cobiss.net/cobiss/${country}/en/bib/search?c=bn%3D${isbn}&db=cobib`,
  }),
  detail: (body) => {
    const record = /["/]bib\/(\d+)/.exec(body)?.[1];
    return record ? { url: `https://plus-legacy.cobiss.net/cobiss/${country}/en/bib/COBIB/${record}/full` } : undefined;
  },
  parse: (body, detail) => {
    if (!body.includes("COBISS Plus")) throw new Error("not a COBISS page");
    if (!detail) return [];
    const record = JSON.parse(detail);
    const all = (key: string): string[] =>
      record[key]?.value.split(/\s*<br>\s*/).map((v: string) => unescape(v).trim()).filter(Boolean) ?? [];
    const [title, subtitle] = all("titleCard")[0]?.split(" / ")[0].split(" : ") ?? [];
    return [
      {
        title: clean(title),
        subtitle: clean(subtitle),
        authors: all("author700701"),
        contributors: all("otherAuthor702"),
        publisher: all("publisherCard")[0],
        date: all("publishDate")[0],
        language: all("languageCard")[0],
        pages: all("ph_descriptionCard")[0],
        series: all("seriesCard")[0],
        subjects: [...all("otherSubjects"), ...all("subjectCardUncon")],
        isbns: all("isbnCard"),
      },
    ];
  },
});

const googleHeaders: Record<string, string> = process.env.GOOGLE_API_KEY
  ? { "X-goog-api-key": process.env.GOOGLE_API_KEY }
  : {};

export const sources: Source[] = [
  {
    id: "google",
    name: "Google Books",
    request: (isbn) => ({
      url: `https://www.googleapis.com/books/v1/volumes?q=isbn:${isbn}`,
      headers: googleHeaders,
    }),
    detail: (body) => {
      const id = JSON.parse(body).items?.[0].id;
      return id && { url: `https://www.googleapis.com/books/v1/volumes/${id}`, headers: googleHeaders };
    },
    parse: (body, detail) =>
      (detail ? [JSON.parse(detail), ...JSON.parse(body).items.slice(1)] : (JSON.parse(body).items ?? [])).map(({ volumeInfo: v }: any) => ({
        title: v.title,
        subtitle: v.subtitle,
        authors: v.authors,
        publisher: v.publisher,
        date: v.publishedDate,
        language: v.language,
        pages: v.pageCount ? String(v.pageCount) : undefined,
        subjects: v.categories,
        description: v.description,
        cover: v.imageLinks?.thumbnail?.replace("http:", "https:"),
        isbns: v.industryIdentifiers?.map((i: any) => i.identifier),
      })),
  },
  {
    id: "openlibrary",
    name: "Open Library",
    request: (isbn) => ({
      url: `https://openlibrary.org/api/books?bibkeys=ISBN:${isbn}&jscmd=details&format=json`,
    }),
    // The author is sometimes only on the work, not on the edition
    detail: (body, isbn) =>
      Object.values(JSON.parse(body)).some(({ details }: any) => !details.authors)
        ? { url: `https://openlibrary.org/search.json?isbn=${isbn}&fields=author_name` }
        : undefined,
    parse: (body, detail) =>
      Object.values(JSON.parse(body)).map(({ details: d }: any) => ({
        title: d.title,
        subtitle: d.subtitle,
        authors: d.authors?.map((a: any) => a.name) ?? (detail && JSON.parse(detail).docs[0]?.author_name),
        contributors: d.contributors?.map((c: any) => `${c.name} | ${c.role}`),
        publisher: d.publishers?.join(", "),
        date: d.publish_date,
        language: d.languages?.map((l: any) => l.key.split("/").pop()).join(", "),
        originalLanguage: d.translated_from?.map((l: any) => l.key.split("/").pop()).join(", "),
        originalTitle: d.translation_of,
        pages: d.number_of_pages ? String(d.number_of_pages) : d.pagination,
        series: d.series?.join(", "),
        subjects: d.subjects,
        description: d.description?.value ?? d.description,
        cover: d.covers?.[0] > 0 ? `https://covers.openlibrary.org/b/id/${d.covers[0]}-M.jpg` : undefined,
        isbns: [...(d.isbn_13 ?? []), ...(d.isbn_10 ?? [])],
      })),
  },
  { id: "bne", name: "BNE (Spain)", request: alma("catalogo.bne.es", "34BNE_INST"), parse: parseMarc21 },
  {
    id: "ccuc",
    name: "CCUC (Catalonia)",
    request: alma("csuc-network.alma.exlibrisgroup.com", "34CSUC_NETWORK"),
    parse: parseMarc21,
  },
  {
    id: "loc",
    name: "Library of Congress",
    request: (isbn) => ({
      url: `http://lx2.loc.gov:210/lcdb?version=1.1&operation=searchRetrieve&recordSchema=marcxml&maximumRecords=10&query=bath.isbn=${isbn}`,
    }),
    parse: parseMarc21,
  },
  {
    id: "dnb",
    name: "DNB (Germany)",
    request: (isbn) => ({
      url: `https://services.dnb.de/sru/dnb?version=1.1&operation=searchRetrieve&recordSchema=MARC21-xml&maximumRecords=10&query=isbn%3D${isbn}`,
    }),
    parse: parseMarc21,
  },
  {
    id: "bnf",
    name: "BnF (France)",
    request: (isbn) => ({
      url: `https://catalogue.bnf.fr/api/SRU?version=1.2&operation=searchRetrieve&recordSchema=unimarcxchange&maximumRecords=10&query=bib.fuzzyISBN%20adj%20%22${isbn}%22`,
    }),
    parse: (body) => marcXml(body).map(unimarc),
  },
  {
    id: "bnpoland",
    name: "BN (Poland)",
    request: (isbn) => ({ url: `https://data.bn.org.pl/api/institutions/bibs.json?isbnIssn=${isbn}` }),
    parse: (body) =>
      JSON.parse(body).bibs.map(({ marc }: any) => {
        const entries: [string, any][] = marc.fields.flatMap((f: any) => Object.entries(f));
        return marc21({
          control: Object.fromEntries(entries.filter(([, v]) => typeof v === "string")),
          fields: entries
            .filter(([, v]) => typeof v !== "string")
            .map(([tag, v]) => ({ tag, subs: v.subfields.flatMap((s: any) => Object.entries(s)) })),
        });
      }),
  },
  {
    id: "libris",
    name: "LIBRIS (Sweden)",
    request: (isbn) => ({ url: `http://libris.kb.se/xsearch?query=isbn:${isbn}&format=json` }),
    parse: (body) =>
      JSON.parse(body).xsearch.list.map((r: any) => ({
        title: r.title,
        authors: [r.creator].flat().filter(Boolean),
        publisher: [r.publisher].flat().filter(Boolean).join(", "),
        date: [r.date].flat().filter(Boolean).join(", "),
        language: [r.language].flat().filter(Boolean).join(", "),
        isbns: [r.isbn].flat().filter(Boolean),
      })),
  },
  {
    id: "inventaire",
    name: "Inventaire",
    request: (isbn) => ({
      url: `https://inventaire.io/api/entities/by-uris?uris=isbn:${isbn}&relatives=wdt:P629|wdt:P50`,
    }),
    parse: (body) => {
      const all: any[] = Object.values(JSON.parse(body).entities ?? {});
      const label = (e: any) => e.labels?.en ?? e.labels?.fromclaims ?? Object.values(e.labels ?? {})[0];
      return all
        .filter((e) => e.type === "edition")
        .map((e) => ({
          title: e.claims["wdt:P1476"]?.[0],
          subtitle: e.claims["wdt:P1680"]?.[0],
          authors: all.filter((x) => x.type === "human").map(label),
          date: e.claims["wdt:P577"]?.[0],
          language: e.originalLang,
          originalTitle: all.filter((x) => x.type === "work").map(label)[0],
          pages: e.claims["wdt:P1104"]?.[0]?.toString(),
          cover: e.claims["invp:P2"]?.[0] && `https://inventaire.io/img/entities/${e.claims["invp:P2"][0]}`,
          isbns: e.claims["wdt:P212"],
        }));
    },
  },
  {
    id: "sudoc",
    name: "SUDOC (France, universities)",
    request: (isbn) => ({
      url: `https://www.sudoc.abes.fr/cbs/sru/?version=1.1&operation=searchRetrieve&recordSchema=unimarc&maximumRecords=10&query=isb%3D${isbn}`,
    }),
    parse: (body) => marcXml(body).map(unimarc),
  },
  {
    id: "swisscovery",
    name: "swisscovery (Switzerland)",
    request: alma("swisscovery.slsp.ch", "41SLSP_NETWORK"),
    parse: parseMarc21,
  },
  {
    id: "obv",
    name: "OBV (Austria)",
    request: alma("obv-at-obvsg.alma.exlibrisgroup.com", "43ACC_NETWORK"),
    parse: parseMarc21,
  },
  {
    id: "bibsys",
    name: "BIBSYS (Norway)",
    request: alma("bibsys.alma.exlibrisgroup.com", "47BIBSYS_NETWORK"),
    parse: parseMarc21,
  },
  {
    id: "sbn",
    name: "SBN (Italy)",
    request: (isbn) => ({ url: `https://opac.sbn.it/opacmobilegw/search.json?isbn=${isbn}` }),
    // The author and translator credits are part of the title: "Title / Author ; translated by ..."
    parse: (body) =>
      JSON.parse(body).briefRecords.map((r: any) => ({
        title: clean(r.titolo?.split(" / ")[0]),
        authors: r.autorePrincipale ? [r.autorePrincipale] : undefined,
        contributors: r.titolo?.includes(" / ") ? [r.titolo.split(" / ").slice(1).join(" / ")] : undefined,
        publisher: clean(/ : (.*),[^,]*$/.exec(r.pubblicazione)?.[1]),
        date: clean(/,([^,]*)$/.exec(r.pubblicazione)?.[1]),
        isbns: r.isbn ? [r.isbn] : undefined,
      })),
  },
  {
    id: "kb",
    name: "KB (Netherlands)",
    request: (isbn) => ({
      url: `https://jsru.kb.nl/sru/sru?version=1.2&operation=searchRetrieve&x-collection=GGC&recordSchema=dcx&maximumRecords=10&query=${isbn}`,
    }),
    parse: (body) => {
      if (!/numberOfRecords>/.test(body)) throw new Error("not an SRU response");
      return [...body.matchAll(/<srw_dc:dc[\s>].*?<\/srw_dc:dc>/gs)].map(([record]) => {
        const all = (tag: string, attribute = "") =>
          [...record.matchAll(new RegExp(`<${tag}(?=[\\s>])([^>]*)>([^<]*)`, "g"))]
            .filter((m) => m[1].includes(attribute))
            .map((m) => unescape(m[2]).trim());
        return {
          title: all("dc:title")[0],
          authors: all("dc:creator"),
          contributors: all("dc:contributor"),
          publisher: all("dc:publisher")[0],
          date: all("dc:date")[0],
          language: all("dc:language", "ISO639-2")[0],
          pages: all("dcterms:extent")[0],
          subjects: unique(all("dc:subject", 'xml:lang="nl"')),
          description: all("dcterms:abstract")[0],
          isbns: all("dc:identifier", "ISBN"),
        };
      });
    },
  },
  cobiss("cobiss-si", "COBISS (Slovenia)", "si"),
  cobiss("cobiss-sr", "COBISS (Serbia)", "sr"),
  cobiss("cobiss-bh", "COBISS (Bosnia)", "bh"),
  {
    id: "nsk",
    name: "NSK (Croatia)",
    request: alma("bukinet-nsk.alma.exlibrisgroup.com", "385BUKINET_ZANSK"),
    parse: parseMarc21,
  },
];
