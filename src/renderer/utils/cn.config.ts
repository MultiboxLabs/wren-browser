// What `cn` can't read for itself. It takes the names of the theme's sizes,
// corners and shadows from index.css and the files that imports, so none is
// listed here. The build compiles `cn`'s tables from this and that
// (scripts/generate/cn-tables.ts); it is not part of the page.

import { validators } from "cn/config";

export default {
  extend: {
    classGroups: {
      // The theme's durations have names, which `cn` doesn't read.
      duration: [{ duration: [validators.isAny] }],
      // Liquid Glass (index.css): one kind of glass, and one tint, wins.
      glass: ["glass", "glass-clear"],
      "glass-tint": [{ "glass-tint": [validators.isAny] }]
    }
  }
};
