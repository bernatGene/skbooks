<script lang="ts">
  import { commands } from "#lib/bindings.ts";
  import { errorMessage } from "#lib/errors.ts";
  import { m } from "#lib/paraglide/messages.js";
  import { getLocale, locales, setLocale } from "#lib/paraglide/runtime.js";

  let text = $state("");
  let isbn = $state("");
  let error = $state("");

  async function check(event: SubmitEvent) {
    event.preventDefault();
    const result = await commands.normalizeIsbn(text);
    isbn = result.status === "ok" ? result.data : "";
    error = result.status === "error" ? errorMessage(result.error) : "";
  }
</script>

<main>
  <h1>skbooks</h1>

  <form onsubmit={check}>
    <label>{m.isbn()} <input bind:value={text} /></label>
    <button>{m.isbn_check()}</button>
  </form>
  <output>{isbn}</output>
  {#if error}<p role="alert">{error}</p>{/if}

  <label>
    {m.language()}
    <select value={getLocale()} onchange={(e) => setLocale(e.currentTarget.value as "en" | "ca")}>
      {#each locales as locale (locale)}
        <option value={locale}>
          {new Intl.DisplayNames(locale, { type: "language" }).of(locale)}
        </option>
      {/each}
    </select>
  </label>
</main>

<style>
  main {
    font-family: system-ui, sans-serif;
    padding: 2rem;
  }
</style>
