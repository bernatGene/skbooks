# Metadata source comparison (throwaway)

    node --env-file=../../.env server.ts

Open http://localhost:4173. No dependencies; needs Node 24 or later.

- Lists the ISBNs in the scanner prototype's database; reload to pick up new scans. Any ISBN can also be typed in.
- `pretend.json` adds books that were never scanned (other categories and languages), marked "pretend" in the list.
- Google Books needs `GOOGLE_API_KEY`; the other sources need no key.
- Raw responses are saved in `data/` (not in git) and reused. "Fetch again" replaces them.
- A new source is one entry in `sources.ts`: how to request an ISBN, and how to parse the response.
