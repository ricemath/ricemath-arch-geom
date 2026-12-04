import { createRequire } from "node:module";
import { homedir } from "node:os";
import { join } from "node:path";

const tools = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(join(tools, "package.json"));
const tseslint = require("typescript-eslint");
const typescript = require("typescript");

const root = import.meta.dirname;
const config = typescript.readConfigFile(join(root, "tsconfig.json"), typescript.sys.readFile);
const parsed = typescript.parseJsonConfigFileContent(config.config, typescript.sys, root);
const program = typescript.createProgram({
  rootNames: [...parsed.fileNames, ...typescript.sys.readDirectory(join(root, "tests"), [".ts"])],
  options: {
    ...parsed.options,
    types: ["node"],
    typeRoots: [join(tools, "node_modules/@types")],
  },
});

export default tseslint.config(
  {
    files: ["excel/src/**/*.ts", "excel/tests/**/*.ts"],
    extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
    languageOptions: {
      parserOptions: {
        programs: [program],
        tsconfigRootDir: import.meta.dirname,
      },
    },
    linterOptions: { reportUnusedDisableDirectives: "error" },
    rules: {
      "no-warning-comments": ["error", { terms: ["todo", "fixme", "xxx", "hack"] }],
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);

