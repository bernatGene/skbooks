<script lang="ts">
  import { commands, type BookFields, type BookSummary } from "./bindings.ts";
  import { coverUrl } from "./covers.ts";
  import { change, library } from "./library.svelte.ts";
  import { m } from "./paraglide/messages.js";

  let title = $state("");
  let author = $state("");
  let isbn = $state("");
  let repeated: BookSummary[] = $state([]);

  const fields = (): BookFields => ({
    isbn13: isbn,
    issn: null,
    title,
    subtitle: null,
    category: null,
    publisher: null,
    year: null,
    languages: [],
    original_title: null,
    original_language: null,
    pages: null,
    series: null,
    series_number: null,
    volume: null,
    description: null,
    notes: null,
    copies: 1,
  });

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    const found = isbn.trim() ? await commands.booksWithIsbn(isbn) : undefined;
    repeated = found?.status === "ok" ? found.data : [];
    if (!repeated.length) await create(false);
  }

  async function create(allowRepeatedIsbn: boolean) {
    const people = author.trim()
      ? [{ person_id: null, name: author, role: "author" as const }]
      : [];
    if (await change(commands.createBook(fields(), people, null, allowRepeatedIsbn))) clear();
  }

  async function addCopy(bookId: number) {
    if (await change(commands.addCopy(bookId))) clear();
  }

  function clear() {
    title = author = isbn = "";
    repeated = [];
  }

  function move(bookId: number, shelf: string) {
    return change(
      commands.moveBooks([{ book_id: bookId, shelf_id: shelf ? Number(shelf) : null }]),
    );
  }

  async function upload(bookId: number, input: HTMLInputElement) {
    const file = input.files?.[0];
    if (!file) return;
    const bytes = Array.from(new Uint8Array(await file.arrayBuffer()));
    await change(commands.setCover(bookId, bytes));
    input.value = "";
  }
</script>

<section>
  <h2>{m.books()}</h2>
  <form onsubmit={submit}>
    <input bind:value={title} aria-label={m.title()} placeholder={m.title()} />
    <input bind:value={author} aria-label={m.author()} placeholder={m.author()} />
    <input bind:value={isbn} aria-label={m.isbn()} placeholder={m.isbn()} />
    <button>{m.add()}</button>
  </form>

  {#if repeated.length}
    <div role="alert">
      <p>{m.isbn_repeated()}</p>
      {#each repeated as book (book.id)}
        <p>{book.title} <button onclick={() => addCopy(book.id)}>{m.another_copy()}</button></p>
      {/each}
      <button onclick={() => create(true)}>{m.different_book()}</button>
    </div>
  {/if}

  <ul>
    {#each library.books as book (book.id)}
      <li>
        {#if book.cover}
          {#await coverUrl(book.cover) then url}<img src={url} alt="" />{/await}
        {/if}
        <div>
          <strong>{book.title}</strong>
          {book.authors.join(", ")}
          <div>{book.isbn13} · {m.copies()}: {book.copies}</div>
          <select
            aria-label={m.shelf()}
            value={book.shelf_id ?? ""}
            onchange={(event) => move(book.id, event.currentTarget.value)}
          >
            <option value="">{m.not_placed()}</option>
            {#each library.bookcases as bookcase (bookcase.id)}
              {#each bookcase.shelves as shelf (shelf.id)}
                <option value={shelf.id}>{bookcase.name}, {m.shelf()} {shelf.number}</option>
              {/each}
            {/each}
          </select>
          <label>
            {m.cover()}
            <input
              type="file"
              accept="image/jpeg,image/png,image/webp"
              onchange={(event) => upload(book.id, event.currentTarget)}
            />
          </label>
          <button onclick={() => change(commands.deleteBook(book.id))}>{m.delete()}</button>
        </div>
      </li>
    {/each}
  </ul>
</section>

<style>
  li {
    display: flex;
    gap: 1rem;
    margin-block: 1rem;
  }

  img {
    height: 6rem;
  }
</style>
