import { ArchGeomError, type LoadedModule } from "../../wasm/js/arch-geom.js";

/** The Excel error codes a custom function can return. */
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

let current: LoadedModule | undefined;

let makeError: ErrorFactory = (code, message) => new Error(`${code} ${message}`);

/** Set the loaded wasm module that every custom function calls. */
export function setEngine(module: LoadedModule): void {
  current = module;
}

/** The loaded wasm module; throws before `setEngine` ran. */
export function engine(): LoadedModule {
  if (current === undefined) {
    throw new Error("engine is not set: call setEngine first");
  }
  return current;
}

/** Set the factory of Excel errors (the add-in passes `CustomFunctions.Error`). */
export function setErrorFactory(factory: ErrorFactory): void {
  makeError = factory;
}

/** The #N/A error of an output that has no usable uncertainty; the text holds the reason. */
export function unavailable(reason: string): Error {
  return makeError("#N/A", reason);
}

/** Run `fn`; map a wrapper error to an Excel error, pass any other exception. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (error instanceof ArchGeomError) {
      if (error.code === "invalid_input") {
        throw makeError("#NUM!", `invalid input ${error.input}: ${error.reason}`);
      }
      if (error.code === "bad_std_dev" || error.code === "bad_correlation") {
        throw makeError("#NUM!", `${error.code} ${error.input}: ${error.reason}`);
      }
      if (error.code === "unavailable") {
        throw makeError("#N/A", `no usable uncertainty: ${error.reason}`);
      }
      if (error.code === "not_finite") {
        throw makeError("#NUM!", `no value: ${error.reason}`);
      }
      throw makeError("#VALUE!", `${error.code}: ${error.reason}`);
    }
    throw error;
  }
}
