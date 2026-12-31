<script lang="ts">
  import { commands } from "./bindings.ts";
  import { change, library } from "./library.svelte.ts";
  import { m } from "./paraglide/messages.js";

  let bookcaseName = $state("");

  async function addBookcase(event: SubmitEvent) {
    event.preventDefault();
    if (await change(commands.createBookcase(bookcaseName))) bookcaseName = "";
  }

  async function addShelf(event: SubmitEvent, bookcaseId: number) {
    event.preventDefault();
    const form = event.currentTarget as HTMLFormElement;
    const name = String(new FormData(form).get("name"));
    if (await change(commands.createShelf(bookcaseId, name))) form.reset();
  }
</script>

<section>
  <h2>{m.bookcases()}</h2>
  {#each library.bookcases as bookcase (bookcase.id)}
    <h3>
      {bookcase.name}
      <button onclick={() => change(commands.deleteBookcase(bookcase.id))}>{m.delete()}</button>
    </h3>
    <ul>
      {#each bookcase.shelves as shelf (shelf.id)}
        <li>
          {shelf.name} ({shelf.book_count})
          <button onclick={() => change(commands.deleteShelf(shelf.id))}>{m.delete()}</button>
        </li>
      {/each}
    </ul>
    <form onsubmit={(event) => addShelf(event, bookcase.id)}>
      <input name="name" aria-label={m.shelf_new()} placeholder={m.shelf_new()} />
      <button>{m.add()}</button>
    </form>
  {/each}
  <form onsubmit={addBookcase}>
    <input bind:value={bookcaseName} aria-label={m.bookcase_new()} placeholder={m.bookcase_new()} />
    <button>{m.add()}</button>
  </form>
</section>
