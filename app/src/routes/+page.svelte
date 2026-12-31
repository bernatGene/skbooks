<script lang="ts">
  import BooksSection from "#lib/BooksSection.svelte";
  import { library, load } from "#lib/library.svelte.ts";
  import { m } from "#lib/paraglide/messages.js";
  import { getLocale, locales, setLocale } from "#lib/paraglide/runtime.js";
  import ShelvesSection from "#lib/ShelvesSection.svelte";
  import { onMount } from "svelte";

  onMount(load);
</script>

<!-- Only for trying the commands. The real screens are designed in step 7. -->
<main>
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
  {#if library.error}<p role="alert">{library.error}</p>{/if}
  <ShelvesSection />
  <BooksSection />
</main>

<style>
  main {
    font-family: system-ui, sans-serif;
    padding: 1rem 2rem;
  }
</style>
