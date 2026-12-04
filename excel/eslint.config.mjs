import { createRequire } from "node:module";
import { homedir } from "node:os";
import { join } from "node:path";

const tools = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(join(tools, "package.json"));
const tseslint = require("typescript-eslint");
const typescript = require("typescript");

export default tseslint.config(
  { ignores: ["tools/**"] },
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    files: ["src/**/*.ts", "tests/**/*.ts"],
    languageOptions: {
      parserOptions: {
        projectService: {
          allowDefaultProject: ["tests/*.ts"],
          defaultProject: "tsconfig.json",
          maximumDefaultProjectFileMatchCount_THIS_WILL_SLOW_DOWN_LINTING: 8,
        },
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

export { typescript };
