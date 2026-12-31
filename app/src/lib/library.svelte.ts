import { commands, type AppError, type Bookcase, type BookSummary } from "./bindings.ts";
import { errorMessage } from "./errors.ts";

type Result<T> = { status: "ok"; data: T } | { status: "error"; error: AppError };

/** What the page shows. Reloaded after every change. */
export const library = $state({
  bookcases: [] as Bookcase[],
  books: [] as BookSummary[],
  error: "",
});

export async function load() {
  const [bookcases, books] = await Promise.all([commands.listBookcases(), commands.listBooks()]);
  if (bookcases.status === "ok") library.bookcases = bookcases.data;
  if (books.status === "ok") library.books = books.data;
  const failed = [bookcases, books].find((result) => result.status === "error");
  if (failed?.status === "error") library.error = errorMessage(failed.error);
}

/** Runs a change, shows its error if any, and returns whether it worked. */
export async function change(result: Promise<Result<unknown>>) {
  const done = await result;
  library.error = done.status === "error" ? errorMessage(done.error) : "";
  await load();
  return done.status === "ok";
}
