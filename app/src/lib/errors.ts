import type { AppError } from "./bindings.ts";
import { m } from "./paraglide/messages.js";

const messages: Record<AppError["code"], () => string> = {
  invalid_isbn: m.error_invalid_isbn,
};

export const errorMessage = (error: AppError) => messages[error.code]();
