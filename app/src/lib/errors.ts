import type { AppError } from "./bindings.ts";
import { m } from "./paraglide/messages.js";

const messages: Record<AppError["code"], () => string> = {
  invalid_isbn: m.error_invalid_isbn,
  isbn_exists: m.error_isbn_exists,
  invalid_copies: m.error_invalid_copies,
  invalid_image: m.error_invalid_image,
  required: m.error_required,
  bookcase_has_shelves: m.error_bookcase_has_shelves,
  not_found: m.error_not_found,
  database: m.error_database,
  file: m.error_file,
};

export const errorMessage = (error: AppError) => messages[error.code]();
