use frizbee::{CaseMatching, Config, Matcher, Pattern, PatternConfig};
use nucleo_matcher::pattern::{Atom, AtomKind, CaseMatching as NCase, Normalization};
use nucleo_matcher::{Config as NConfig, Matcher as NMatcher, Utf32Str, Utf32String};
use rapidfuzz::distance::osa;
use std::collections::HashMap;
use std::time::Instant;

fn clean(s: &str) -> String {
    let s = s.to_lowercase().replace("l·l", "ll").replace("ŀl", "ll");
    let s = any_ascii::any_ascii(&s).to_lowercase();
    s.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

fn typos(word: &str) -> usize {
    match word.len() { 0..=3 => 0, 4..=7 => 1, _ => 2 }
}

struct Book { title: String, people: String, main: String, other: String, sample: bool }

type Hits = Vec<(f32, u32)>;

fn rank(mut hits: Hits, books: &[Book]) -> Hits {
    hits.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| books[a.1 as usize].main.len().cmp(&books[b.1 as usize].main.len())));
    hits
}

trait Engine { fn search(&mut self, q: &str, books: &[Book]) -> Hits; }

struct Nucleo { m: NMatcher, main: Vec<Utf32String>, other: Vec<Utf32String> }
impl Engine for Nucleo {
    fn search(&mut self, q: &str, books: &[Book]) -> Hits {
        let atoms: Vec<Atom> = q.split(' ').map(|w| Atom::new(w, NCase::Ignore, Normalization::Never, AtomKind::Fuzzy, false)).collect();
        let mut hits = vec![];
        'book: for i in 0..books.len() {
            let mut total = 0.0;
            for a in &atoms {
                let m = a.score(self.main[i].slice(..) as Utf32Str, &mut self.m).unwrap_or(0) as f32;
                let o = a.score(self.other[i].slice(..) as Utf32Str, &mut self.m).unwrap_or(0) as f32 / 2.0;
                if m.max(o) == 0.0 { continue 'book }
                total += m.max(o);
            }
            hits.push((total, i as u32));
        }
        rank(hits, books)
    }
}

struct Frizbee { main: Vec<String>, other: Vec<String> }
impl Engine for Frizbee {
    fn search(&mut self, q: &str, books: &[Book]) -> Hits {
        let mut total = vec![0f32; books.len()];
        let mut words = vec![0u8; books.len()];
        let n = q.split(' ').count() as u8;
        for w in q.split(' ') {
            let p = Pattern::new(w, PatternConfig::default().max_typos(Some(typos(w) as u16)));
            let mut m = Matcher::new(p, &Config::default().casing(CaseMatching::Ignore));
            let mut best = vec![0f32; books.len()];
            for h in m.match_list(&self.main) { best[h.index as usize] = h.score as f32 }
            for h in m.match_list(&self.other) { let b = &mut best[h.index as usize]; *b = b.max(h.score as f32 / 2.0) }
            for i in 0..best.len() { if best[i] > 0.0 { total[i] += best[i]; words[i] += 1 } }
        }
        rank((0..books.len()).filter(|&i| words[i] == n).map(|i| (total[i], i as u32)).collect(), books)
    }
}

struct Words { vocab: Vec<String>, main: Vec<Vec<u32>>, other: Vec<Vec<u32>> }
impl Words {
    fn new(books: &[Book]) -> Self {
        let mut ids = HashMap::new();
        let mut vocab = vec![];
        let mut index = |text: &str| text.split(' ').filter(|w| !w.is_empty()).map(|w| *ids.entry(w.to_string()).or_insert_with(|| { vocab.push(w.to_string()); vocab.len() as u32 - 1 })).collect::<Vec<u32>>();
        let main = books.iter().map(|b| index(&b.main)).collect();
        let other = books.iter().map(|b| index(&b.other)).collect();
        Words { vocab, main, other }
    }
    fn score(q: &str, cmp: &osa::BatchComparator<u8>, w: &str) -> f32 {
        if w == q { return 100.0 }
        if w.starts_with(q) { return 80.0 }
        if q.len() > 2 && w.contains(q) { return 50.0 }
        let max = typos(q);
        if max == 0 || w.len() + max < q.len() { return 0.0 }
        let args = osa::Args::default().score_cutoff(max);
        let whole = cmp.distance_with_args(w.bytes(), &args).map_or(0.0, |d| 70.0 - 15.0 * d as f32);
        let start = (q.len() - 1..=q.len() + 1).filter(|&n| n < w.len()).filter_map(|n| cmp.distance_with_args(w.bytes().take(n), &args)).min().map_or(0.0, |d| 60.0 - 15.0 * d as f32);
        whole.max(start)
    }
}
impl Engine for Words {
    fn search(&mut self, q: &str, books: &[Book]) -> Hits {
        let scores: Vec<Vec<f32>> = q.split(' ').map(|q| {
            let cmp = osa::BatchComparator::new(q.bytes());
            self.vocab.iter().map(|w| Self::score(q, &cmp, w)).collect()
        }).collect();
        let mut hits = vec![];
        'book: for i in 0..books.len() {
            let mut total = 0.0;
            for s in &scores {
                let best = |ids: &[u32]| ids.iter().map(|&w| s[w as usize]).fold(0.0, f32::max);
                let b = best(&self.main[i]).max(best(&self.other[i]) / 2.0);
                if b == 0.0 { continue 'book }
                total += b;
            }
            hits.push((total, i as u32));
        }
        rank(hits, books)
    }
}

struct Rng(u64);
impl Rng { fn below(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 % n as u64) as usize } }

fn damage(words: &[&str], kind: &str, r: &mut Rng) -> Option<String> {
    let mut out: Vec<Vec<u8>> = words.iter().map(|w| w.bytes().collect()).collect();
    let i = (0..out.len()).max_by_key(|&i| out[i].len())?;
    let w = &mut out[i];
    if w.len() < 5 { return None }
    let p = r.below(w.len() - 1);
    match kind {
        "exact" => {}
        "half-typed" => { let n = (w.len() * 6 / 10).max(4); w.truncate(n) }
        "missing letter" => { w.remove(p); }
        "extra letter" => w.insert(p, b'a' + r.below(26) as u8),
        "wrong letter" => { let c = b'a' + r.below(26) as u8; if c == w[p] { return None } w[p] = c }
        _ => { if w[p] == w[p + 1] { return None } w.swap(p, p + 1) }
    }
    Some(out.into_iter().map(|w| String::from_utf8(w).unwrap()).collect::<Vec<_>>().join(" "))
}

fn main() {
    let raw: Vec<serde_json::Value> = serde_json::from_str(&std::fs::read_to_string("books.json").unwrap()).unwrap();
    let list = |v: &serde_json::Value| v.as_array().unwrap().iter().map(|x| clean(x.as_str().unwrap())).collect::<Vec<_>>().join(" ");
    let all: Vec<Book> = raw.iter().map(|b| {
        let (title, people) = (clean(b["title"].as_str().unwrap()), list(&b["people"]));
        Book { main: format!("{title} {people}").trim().to_string(), title, people, other: list(&b["other"]), sample: b["sample"] == true }
    }).collect();
    let show = |i: u32| format!("{} / {}", raw[i as usize]["title"].as_str().unwrap(), raw[i as usize]["people"].as_array().unwrap().first().and_then(|p| p.as_str()).unwrap_or("-"));
    let by_hand: Vec<String> = std::env::args().skip(1).collect();

    for size in [10_000, 20_000] {
        let books = &all[..size.min(all.len())];
        let t = Instant::now();
        let words = Words::new(books);
        println!("\n== {} books, {} distinct words, word index built in {:.0?}, text {} KB", books.len(), words.vocab.len(), t.elapsed(), books.iter().map(|b| b.main.len() + b.other.len()).sum::<usize>() / 1024);
        let mut engines: Vec<(&str, Box<dyn Engine>)> = vec![
            ("nucleo", Box::new(Nucleo { m: NMatcher::new(NConfig::DEFAULT), main: books.iter().map(|b| b.main.as_str().into()).collect(), other: books.iter().map(|b| b.other.as_str().into()).collect() })),
            ("frizbee", Box::new(Frizbee { main: books.iter().map(|b| b.main.clone()).collect(), other: books.iter().map(|b| b.other.clone()).collect() })),
            ("words", Box::new(words)),
        ];

        if !by_hand.is_empty() {
            for q in &by_hand {
                let q = clean(q);
                println!("\n\"{q}\"");
                for (name, e) in &mut engines {
                    let h = e.search(&q, books);
                    println!("  {name:8} {:5} hits  {}", h.len(), h.iter().take(3).map(|h| show(h.1)).collect::<Vec<_>>().join("  |  "));
                }
            }
            continue;
        }

        let mut r = Rng(42);
        let targets: Vec<&Book> = books.iter().filter(|b| b.sample).chain(books.iter().filter(|b| !b.sample).take(300)).collect();
        let mut queries: Vec<(&str, &str, String, Vec<&str>)> = vec![];
        for b in &targets {
            let surname = b.people.split(' ').take(2).last().unwrap_or("");
            let title: Vec<&str> = b.title.split(' ').filter(|w| w.len() > 3).take(3).collect();
            let both: Vec<&str> = [surname].into_iter().chain(title.first().copied()).collect();
            for (field, want) in [("author", vec![surname]), ("title", title), ("both", both)] {
                for kind in ["exact", "half-typed", "missing letter", "extra letter", "wrong letter", "swapped"] {
                    if let Some(q) = damage(&want, kind, &mut r) { queries.push((field, kind, q, want.clone())) }
                }
            }
        }
        println!("{} searches", queries.len());
        for (name, e) in &mut engines {
            println!("\n{name}\n  {:16} {:>8} {:>8} {:>8} {:>12}", "", "first", "top 10", "missed", "median hits");
            for kind in ["exact", "half-typed", "missing letter", "extra letter", "wrong letter", "swapped"] {
                for field in ["author", "title", "both"] {
                    let (mut n, mut first, mut ten, mut miss, mut sizes) = (0, 0, 0, 0, vec![]);
                    for (_, _, q, want) in queries.iter().filter(|q| q.0 == field && q.1 == kind) {
                        let h = e.search(q, books);
                        let pos = h.iter().position(|h| { let b = &books[h.1 as usize]; want.iter().all(|w| b.main.split(' ').chain(b.other.split(' ')).any(|x| x == *w)) });
                        n += 1; sizes.push(h.len());
                        first += (pos == Some(0)) as i32; ten += pos.is_some_and(|p| p < 10) as i32; miss += pos.is_none() as i32;
                    }
                    sizes.sort();
                    let pct = |x: i32| format!("{:.0}%", 100.0 * x as f32 / n as f32);
                    println!("  {kind:15}{field:7} n={n:3} {:>5} {:>6} {:>6} {:>8}", pct(first), pct(ten), pct(miss), sizes[n / 2]);
                }
            }
            let mut times = vec![];
            for (_, _, q, _) in queries.iter().step_by(10) {
                for n in 1..=q.len() {
                    let part = q[..n].trim();
                    let t = Instant::now();
                    std::hint::black_box(e.search(part, books));
                    times.push(t.elapsed().as_secs_f32() * 1000.0);
                }
            }
            times.sort_by(f32::total_cmp);
            println!("  per keystroke ({}): median {:.2} ms, 95% {:.2} ms, worst {:.2} ms", times.len(), times[times.len() / 2], times[times.len() * 95 / 100], times.last().unwrap());
        }
    }
}
