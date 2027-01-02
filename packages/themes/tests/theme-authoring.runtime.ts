/** Original independent runtime recipe inputs; no programmatic oracle derived from candidate output. */
import { defineTheme, validateThemeData, ThemeValidationError } from "../src/define-theme";
import { authoredTheme, themeFixture } from "./theme-fixture";

declare const console: { log(...values: unknown[]): void };
type R = Record<string, unknown>;
type SetUpdate = { readonly op: "set"; readonly path: readonly string[]; readonly value: unknown };
type Update =
  | SetUpdate
  | { readonly op: "delete"; readonly path: readonly string[] }
  | { readonly op: "construct"; readonly path: readonly string[]; readonly recipe: string }
  | { readonly op: "reverse-own-data-key-order-recursively" | "plain-null-prototype-recursively" }
  | { readonly op: "add-color-alias-chain"; readonly startIndex: number; readonly count: number; readonly namePattern: string; readonly lastTarget: string }
  | { readonly op: "fill-families-to-count"; readonly counts: Readonly<Record<string, number>>; readonly rolePattern: string; readonly template: Readonly<Record<string, unknown>> }
  | { readonly op: "after-success-mutate-author-input"; readonly changes: readonly SetUpdate[] };
type Positive = { readonly id: string; readonly updates: readonly Update[]; readonly expected: { readonly ok: true; readonly check: string } };
type Negative = { readonly id: string; readonly updates: readonly Update[]; readonly expected: { readonly ok: false; readonly reason: string; readonly family?: string } };

const originalCanonicalData = {
  "id": "lab.preview",
  "tokens": {
    "breakpoints": {
      "compact": {
        "unit": "px",
        "value": 480
      },
      "lab.compact": {
        "kind": "alias",
        "role": "compact"
      },
      "wide": {
        "unit": "px",
        "value": 1024
      }
    },
    "colors": {
      "border": "#666666",
      "canvas": "#ffffff",
      "focus": "#171717",
      "hover": "#e5e5e5",
      "lab.ink": "#777777",
      "lab.quiet": {
        "kind": "alias",
        "role": "lab.ink"
      },
      "pressed": "#d4d4d4",
      "selection": "#d4d4d4",
      "selection-mark": "#171717",
      "solid-surface": "#171717",
      "solid-text": "#ffffff",
      "surface": "#f5f5f5",
      "surface-raised": "#ebebeb",
      "text": "#171717",
      "text-secondary": "#525252"
    },
    "fonts": {
      "body": {
        "family": "system-sans",
        "lineHeight": {
          "unit": "ratio",
          "value": 1.5
        },
        "size": {
          "unit": "px",
          "value": 14
        },
        "weight": 400
      },
      "lab.reading": {
        "family": "system-serif",
        "lineHeight": {
          "unit": "ratio",
          "value": 1.6
        },
        "size": {
          "unit": "px",
          "value": 16
        },
        "weight": 500
      },
      "mono": {
        "family": "system-mono",
        "lineHeight": {
          "unit": "ratio",
          "value": 1.5
        },
        "size": {
          "unit": "px",
          "value": 13
        },
        "weight": 400
      }
    },
    "motion": {
      "lab.pause": {
        "duration": {
          "unit": "ms",
          "value": 240
        },
        "easing": "linear"
      },
      "none": {
        "duration": {
          "unit": "ms",
          "value": 0
        },
        "easing": "linear"
      },
      "standard": {
        "duration": {
          "unit": "ms",
          "value": 120
        },
        "easing": "ease-out"
      }
    },
    "radii": {
      "lab.edge": {
        "kind": "alias",
        "role": "small"
      },
      "large": {
        "unit": "px",
        "value": 8
      },
      "medium": {
        "unit": "px",
        "value": 4
      },
      "none": {
        "unit": "px",
        "value": 0
      },
      "small": {
        "unit": "px",
        "value": 2
      }
    },
    "shadows": {
      "lab.lift": {
        "kind": "alias",
        "role": "raised"
      },
      "none": {
        "kind": "none"
      },
      "raised": {
        "blur": {
          "unit": "px",
          "value": 4
        },
        "color": {
          "kind": "color-ref",
          "role": "border"
        },
        "kind": "shadow",
        "spread": {
          "unit": "px",
          "value": 0
        },
        "x": {
          "unit": "px",
          "value": 0
        },
        "y": {
          "unit": "px",
          "value": 2
        }
      }
    },
    "spacing": {
      "lab.gap": {
        "kind": "alias",
        "role": "medium"
      },
      "large": {
        "unit": "px",
        "value": 16
      },
      "medium": {
        "unit": "px",
        "value": 8
      },
      "none": {
        "unit": "px",
        "value": 0
      },
      "small": {
        "unit": "px",
        "value": 4
      }
    },
    "surfaces": {
      "canvas": {
        "background": {
          "kind": "color-ref",
          "role": "canvas"
        },
        "border": {
          "kind": "color-ref",
          "role": "border"
        },
        "foreground": {
          "kind": "color-ref",
          "role": "text"
        }
      },
      "lab.panel": {
        "background": {
          "kind": "color-ref",
          "role": "surface"
        },
        "border": {
          "kind": "color-ref",
          "role": "border"
        },
        "foreground": {
          "kind": "color-ref",
          "role": "lab.quiet"
        }
      },
      "panel": {
        "background": {
          "kind": "color-ref",
          "role": "surface"
        },
        "border": {
          "kind": "color-ref",
          "role": "border"
        },
        "foreground": {
          "kind": "color-ref",
          "role": "text"
        }
      },
      "raised": {
        "background": {
          "kind": "color-ref",
          "role": "surface-raised"
        },
        "border": {
          "kind": "color-ref",
          "role": "border"
        },
        "foreground": {
          "kind": "color-ref",
          "role": "text"
        }
      },
      "solid": {
        "background": {
          "kind": "color-ref",
          "role": "solid-surface"
        },
        "border": {
          "kind": "color-ref",
          "role": "border"
        },
        "foreground": {
          "kind": "color-ref",
          "role": "solid-text"
        }
      }
    }
  },
  "version": 1
} as const;
const originalCanonicalJson = "{\"id\":\"lab.preview\",\"tokens\":{\"breakpoints\":{\"compact\":{\"unit\":\"px\",\"value\":480},\"lab.compact\":{\"kind\":\"alias\",\"role\":\"compact\"},\"wide\":{\"unit\":\"px\",\"value\":1024}},\"colors\":{\"border\":\"#666666\",\"canvas\":\"#ffffff\",\"focus\":\"#171717\",\"hover\":\"#e5e5e5\",\"lab.ink\":\"#777777\",\"lab.quiet\":{\"kind\":\"alias\",\"role\":\"lab.ink\"},\"pressed\":\"#d4d4d4\",\"selection\":\"#d4d4d4\",\"selection-mark\":\"#171717\",\"solid-surface\":\"#171717\",\"solid-text\":\"#ffffff\",\"surface\":\"#f5f5f5\",\"surface-raised\":\"#ebebeb\",\"text\":\"#171717\",\"text-secondary\":\"#525252\"},\"fonts\":{\"body\":{\"family\":\"system-sans\",\"lineHeight\":{\"unit\":\"ratio\",\"value\":1.5},\"size\":{\"unit\":\"px\",\"value\":14},\"weight\":400},\"lab.reading\":{\"family\":\"system-serif\",\"lineHeight\":{\"unit\":\"ratio\",\"value\":1.6},\"size\":{\"unit\":\"px\",\"value\":16},\"weight\":500},\"mono\":{\"family\":\"system-mono\",\"lineHeight\":{\"unit\":\"ratio\",\"value\":1.5},\"size\":{\"unit\":\"px\",\"value\":13},\"weight\":400}},\"motion\":{\"lab.pause\":{\"duration\":{\"unit\":\"ms\",\"value\":240},\"easing\":\"linear\"},\"none\":{\"duration\":{\"unit\":\"ms\",\"value\":0},\"easing\":\"linear\"},\"standard\":{\"duration\":{\"unit\":\"ms\",\"value\":120},\"easing\":\"ease-out\"}},\"radii\":{\"lab.edge\":{\"kind\":\"alias\",\"role\":\"small\"},\"large\":{\"unit\":\"px\",\"value\":8},\"medium\":{\"unit\":\"px\",\"value\":4},\"none\":{\"unit\":\"px\",\"value\":0},\"small\":{\"unit\":\"px\",\"value\":2}},\"shadows\":{\"lab.lift\":{\"kind\":\"alias\",\"role\":\"raised\"},\"none\":{\"kind\":\"none\"},\"raised\":{\"blur\":{\"unit\":\"px\",\"value\":4},\"color\":{\"kind\":\"color-ref\",\"role\":\"border\"},\"kind\":\"shadow\",\"spread\":{\"unit\":\"px\",\"value\":0},\"x\":{\"unit\":\"px\",\"value\":0},\"y\":{\"unit\":\"px\",\"value\":2}}},\"spacing\":{\"lab.gap\":{\"kind\":\"alias\",\"role\":\"medium\"},\"large\":{\"unit\":\"px\",\"value\":16},\"medium\":{\"unit\":\"px\",\"value\":8},\"none\":{\"unit\":\"px\",\"value\":0},\"small\":{\"unit\":\"px\",\"value\":4}},\"surfaces\":{\"canvas\":{\"background\":{\"kind\":\"color-ref\",\"role\":\"canvas\"},\"border\":{\"kind\":\"color-ref\",\"role\":\"border\"},\"foreground\":{\"kind\":\"color-ref\",\"role\":\"text\"}},\"lab.panel\":{\"background\":{\"kind\":\"color-ref\",\"role\":\"surface\"},\"border\":{\"kind\":\"color-ref\",\"role\":\"border\"},\"foreground\":{\"kind\":\"color-ref\",\"role\":\"lab.quiet\"}},\"panel\":{\"background\":{\"kind\":\"color-ref\",\"role\":\"surface\"},\"border\":{\"kind\":\"color-ref\",\"role\":\"border\"},\"foreground\":{\"kind\":\"color-ref\",\"role\":\"text\"}},\"raised\":{\"background\":{\"kind\":\"color-ref\",\"role\":\"surface-raised\"},\"border\":{\"kind\":\"color-ref\",\"role\":\"border\"},\"foreground\":{\"kind\":\"color-ref\",\"role\":\"text\"}},\"solid\":{\"background\":{\"kind\":\"color-ref\",\"role\":\"solid-surface\"},\"border\":{\"kind\":\"color-ref\",\"role\":\"border\"},\"foreground\":{\"kind\":\"color-ref\",\"role\":\"solid-text\"}}}},\"version\":1}";
const positives = [
  {
    "id": "literal-typed-and-decoded",
    "updates": [],
    "expected": {
      "ok": true,
      "check": "exact full canonical input data below; typed and JSON-decoded identical canonical bytes, clone deep frozen, aliases and color refs remain literal unresolved data"
    }
  },
  {
    "id": "reordered-own-data-keys",
    "updates": [
      {
        "op": "reverse-own-data-key-order-recursively"
      }
    ],
    "expected": {
      "ok": true,
      "check": "exact same canonical input data/bytes"
    }
  },
  {
    "id": "plain-null-prototype",
    "updates": [
      {
        "op": "plain-null-prototype-recursively"
      }
    ],
    "expected": {
      "ok": true,
      "check": "exact canonical data/bytes frozen clone without altering input"
    }
  },
  {
    "id": "canonical-required-role-alias",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "colors",
          "focus"
        ],
        "value": {
          "kind": "alias",
          "role": "text"
        }
      }
    ],
    "expected": {
      "ok": true,
      "check": "exact canonical clone retains focus={kind:'alias',role:'text'}, not resolve or mutate"
    }
  },
  {
    "id": "lower-boundaries",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "fonts",
          "body",
          "size"
        ],
        "value": {
          "unit": "px",
          "value": 1
        }
      },
      {
        "op": "set",
        "path": [
          "tokens",
          "fonts",
          "body",
          "weight"
        ],
        "value": 100
      },
      {
        "op": "set",
        "path": [
          "tokens",
          "fonts",
          "body",
          "lineHeight"
        ],
        "value": {
          "unit": "ratio",
          "value": 1
        }
      },
      {
        "op": "set",
        "path": [
          "tokens",
          "spacing",
          "large"
        ],
        "value": {
          "unit": "px",
          "value": 0
        }
      },
      {
        "op": "set",
        "path": [
          "tokens",
          "radii",
          "large"
        ],
        "value": {
          "unit": "px",
          "value": 0
        }
      },
      {
        "op": "set",
        "path": [
          "tokens",
          "shadows",
          "raised"
        ],
        "value": {
          "kind": "shadow",
          "x": {
            "unit": "px",
            "value": -256
          },
          "y": {
            "unit": "px",
            "value": -256
          },
          "blur": {
            "unit": "px",
            "value": 0
          },
          "spread": {
            "unit": "px",
            "value": -256
          },
          "color": {
            "kind": "color-ref",
            "role": "border"
          }
        }
      },
      {
        "op": "set",
        "path": [
          "tokens",
          "motion",
          "standard"
        ],
        "value": {
          "duration": {
            "unit": "ms",
            "value": 0
          },
          "easing": "ease-in"
        }
      },
      {
        "op": "set",
        "path": [
          "tokens",
          "breakpoints",
          "compact"
        ],
        "value": {
          "unit": "px",
          "value": 1
        }
      }
    ],
    "expected": {
      "ok": true,
      "check": "exact canonical clone and allowed lower bounds"
    }
  },
  {
    "id": "upper-boundaries",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "fonts",
          "body",
          "size"
        ],
        "value": {
          "unit": "px",
          "value": 512
        }
      },
      {
        "op": "set",
        "path": [
          "tokens",
          "fonts",
          "body",
          "weight"
        ],
        "value": 900
      },
      {
        "op": "set",
        "path": [
          "tokens",
          "fonts",
          "body",
          "lineHeight"
        ],
        "value": {
          "unit": "ratio",
          "value": 3
        }
      },
      {
        "op": "set",
        "path": [
          "tokens",
          "spacing",
          "large"
        ],
        "value": {
          "unit": "px",
          "value": 256
        }
      },
      {
        "op": "set",
        "path": [
          "tokens",
          "radii",
          "large"
        ],
        "value": {
          "unit": "px",
          "value": 256
        }
      },
      {
        "op": "set",
        "path": [
          "tokens",
          "shadows",
          "raised"
        ],
        "value": {
          "kind": "shadow",
          "x": {
            "unit": "px",
            "value": 256
          },
          "y": {
            "unit": "px",
            "value": 256
          },
          "blur": {
            "unit": "px",
            "value": 256
          },
          "spread": {
            "unit": "px",
            "value": 256
          },
          "color": {
            "kind": "color-ref",
            "role": "border"
          }
        }
      },
      {
        "op": "set",
        "path": [
          "tokens",
          "motion",
          "standard"
        ],
        "value": {
          "duration": {
            "unit": "ms",
            "value": 5000
          },
          "easing": "ease-in-out"
        }
      },
      {
        "op": "set",
        "path": [
          "tokens",
          "breakpoints",
          "wide"
        ],
        "value": {
          "unit": "px",
          "value": 8192
        }
      }
    ],
    "expected": {
      "ok": true,
      "check": "exact canonical clone and allowed upper bounds"
    }
  },
  {
    "id": "same-family-alias16",
    "updates": [
      {
        "op": "add-color-alias-chain",
        "startIndex": 0,
        "count": 16,
        "namePattern": "lab.chainNN",
        "lastTarget": "lab.ink"
      }
    ],
    "expected": {
      "ok": true,
      "check": "16 edges accepted, all aliases retained, no resolved replacement"
    }
  },
  {
    "id": "family64-total91",
    "updates": [
      {
        "op": "fill-families-to-count",
        "counts": {
          "colors": 64
        },
        "rolePattern": "lab.extraNNN",
        "template": {
          "colors": "#777777"
        }
      }
    ],
    "expected": {
      "ok": true,
      "check": "colors64, total91, exact canonical appended literals"
    }
  },
  {
    "id": "total256-all-family-bounded",
    "updates": [
      {
        "op": "fill-families-to-count",
        "counts": {
          "colors": 64,
          "surfaces": 64,
          "fonts": 64,
          "spacing": 50
        },
        "rolePattern": "lab.extraNNN",
        "template": {
          "colors": "#777777",
          "surfaces": {
            "background": {
              "kind": "color-ref",
              "role": "surface"
            },
            "foreground": {
              "kind": "color-ref",
              "role": "text"
            },
            "border": {
              "kind": "color-ref",
              "role": "border"
            }
          },
          "fonts": {
            "family": "system-sans",
            "size": {
              "unit": "px",
              "value": 14
            },
            "weight": 400,
            "lineHeight": {
              "unit": "ratio",
              "value": 1.5
            }
          },
          "spacing": {
            "unit": "px",
            "value": 8
          }
        }
      }
    ],
    "expected": {
      "ok": true,
      "check": "exact total256 all family extents within64, complete canonical data, no expanded alias"
    }
  },
  {
    "id": "input-copy-and-immutability",
    "updates": [
      {
        "op": "after-success-mutate-author-input",
        "changes": [
          {
            "op": "set",
            "path": [
              "tokens",
              "colors",
              "canvas"
            ],
            "value": "#000000"
          },
          {
            "op": "set",
            "path": [
              "tokens",
              "fonts",
              "body",
              "size",
              "value"
            ],
            "value": 42
          },
          {
            "op": "set",
            "path": [
              "tokens",
              "colors",
              "lab.quiet",
              "role"
            ],
            "value": "text"
          }
        ]
      }
    ],
    "expected": {
      "ok": true,
      "check": "output still original exact canonical data, recursively frozen output; input owned and mutable; attempted write to result fails or leaves exact unchanged"
    }
  }
] as const satisfies readonly Positive[];
const negatives = [
  {
    "id": "top-null",
    "updates": [
      {
        "op": "construct",
        "path": [],
        "recipe": "null"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-data"
    }
  },
  {
    "id": "top-array",
    "updates": [
      {
        "op": "construct",
        "path": [],
        "recipe": "[]"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-data"
    }
  },
  {
    "id": "top-function",
    "updates": [
      {
        "op": "construct",
        "path": [],
        "recipe": "function payload"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-data"
    }
  },
  {
    "id": "top-exotic",
    "updates": [
      {
        "op": "construct",
        "path": [],
        "recipe": "Date instance"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-data"
    }
  },
  {
    "id": "top-custom-prototype",
    "updates": [
      {
        "op": "construct",
        "path": [],
        "recipe": "nonplain custom prototype object with same own data"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-data"
    }
  },
  {
    "id": "top-accessor",
    "updates": [
      {
        "op": "construct",
        "path": [
          "id"
        ],
        "recipe": "own enumerable getter throwing/sentinel; getter calls must remain zero"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-data"
    }
  },
  {
    "id": "top-symbol",
    "updates": [
      {
        "op": "construct",
        "path": [],
        "recipe": "add own symbol property"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-data"
    }
  },
  {
    "id": "top-nonenumerable",
    "updates": [
      {
        "op": "construct",
        "path": [
          "id"
        ],
        "recipe": "same id defined own non-enumerable data descriptor"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-data"
    }
  },
  {
    "id": "missing-top-member",
    "updates": [
      {
        "op": "delete",
        "path": [
          "tokens"
        ]
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-envelope"
    }
  },
  {
    "id": "extra-top-member",
    "updates": [
      {
        "op": "set",
        "path": [
          "extra"
        ],
        "value": true
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-envelope"
    }
  },
  {
    "id": "version2",
    "updates": [
      {
        "op": "set",
        "path": [
          "version"
        ],
        "value": 2
      }
    ],
    "expected": {
      "ok": false,
      "reason": "unsupported-version"
    }
  },
  {
    "id": "version-string",
    "updates": [
      {
        "op": "set",
        "path": [
          "version"
        ],
        "value": "1"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "unsupported-version"
    }
  },
  {
    "id": "identity-uppercase",
    "updates": [
      {
        "op": "set",
        "path": [
          "id"
        ],
        "value": "Lab.preview"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-identity"
    }
  },
  {
    "id": "identity-empty",
    "updates": [
      {
        "op": "set",
        "path": [
          "id"
        ],
        "value": ""
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-identity"
    }
  },
  {
    "id": "identity-empty-segment",
    "updates": [
      {
        "op": "set",
        "path": [
          "id"
        ],
        "value": "lab..preview"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-identity"
    }
  },
  {
    "id": "identity-segment25",
    "updates": [
      {
        "op": "set",
        "path": [
          "id"
        ],
        "value": "lab.aaaaaaaaaaaaaaaaaaaaaaaaa"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-identity"
    }
  },
  {
    "id": "missing-family",
    "updates": [
      {
        "op": "delete",
        "path": [
          "tokens",
          "motion"
        ]
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-families"
    }
  },
  {
    "id": "extra-family",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "z-extra"
        ],
        "value": {}
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-families"
    }
  },
  {
    "id": "family-array",
    "updates": [
      {
        "op": "construct",
        "path": [
          "tokens",
          "colors"
        ],
        "recipe": "[]"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-data",
      "family": "colors"
    }
  },
  {
    "id": "family-getter",
    "updates": [
      {
        "op": "construct",
        "path": [
          "tokens",
          "colors",
          "canvas"
        ],
        "recipe": "own enumerable getter spy; getter calls zero"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-data",
      "family": "colors"
    }
  },
  {
    "id": "family-symbol",
    "updates": [
      {
        "op": "construct",
        "path": [
          "tokens",
          "colors"
        ],
        "recipe": "add own symbol property"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-data",
      "family": "colors"
    }
  },
  {
    "id": "nested-value-accessor",
    "updates": [
      {
        "op": "construct",
        "path": [
          "tokens",
          "fonts",
          "body",
          "size",
          "value"
        ],
        "recipe": "own enumerable getter spy; calls zero"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-data",
      "family": "fonts"
    }
  },
  {
    "id": "nested-value-exotic",
    "updates": [
      {
        "op": "construct",
        "path": [
          "tokens",
          "spacing",
          "small"
        ],
        "recipe": "Date instance"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-data",
      "family": "spacing"
    }
  },
  {
    "id": "nested-value-function",
    "updates": [
      {
        "op": "construct",
        "path": [
          "tokens",
          "motion",
          "standard"
        ],
        "recipe": "function"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-data",
      "family": "motion"
    }
  },
  {
    "id": "family-limit65",
    "updates": [
      {
        "op": "fill-families-to-count",
        "counts": {
          "colors": 65
        },
        "rolePattern": "lab.extraNNN",
        "template": {
          "colors": "#777777"
        }
      }
    ],
    "expected": {
      "ok": false,
      "reason": "role-limit",
      "family": "colors"
    }
  },
  {
    "id": "total-limit257",
    "updates": [
      {
        "op": "fill-families-to-count",
        "counts": {
          "colors": 64,
          "surfaces": 64,
          "fonts": 64,
          "spacing": 51
        },
        "rolePattern": "lab.extraNNN",
        "template": {
          "colors": "#777777",
          "surfaces": {
            "background": {
              "kind": "color-ref",
              "role": "surface"
            },
            "foreground": {
              "kind": "color-ref",
              "role": "text"
            },
            "border": {
              "kind": "color-ref",
              "role": "border"
            }
          },
          "fonts": {
            "family": "system-sans",
            "size": {
              "unit": "px",
              "value": 14
            },
            "weight": 400,
            "lineHeight": {
              "unit": "ratio",
              "value": 1.5
            }
          },
          "spacing": {
            "unit": "px",
            "value": 8
          }
        }
      }
    ],
    "expected": {
      "ok": false,
      "reason": "role-limit"
    }
  },
  {
    "id": "missing-required-colors",
    "updates": [
      {
        "op": "delete",
        "path": [
          "tokens",
          "colors",
          "canvas"
        ]
      }
    ],
    "expected": {
      "ok": false,
      "reason": "missing-role",
      "family": "colors"
    }
  },
  {
    "id": "missing-required-surfaces",
    "updates": [
      {
        "op": "delete",
        "path": [
          "tokens",
          "surfaces",
          "canvas"
        ]
      }
    ],
    "expected": {
      "ok": false,
      "reason": "missing-role",
      "family": "surfaces"
    }
  },
  {
    "id": "missing-required-fonts",
    "updates": [
      {
        "op": "delete",
        "path": [
          "tokens",
          "fonts",
          "body"
        ]
      }
    ],
    "expected": {
      "ok": false,
      "reason": "missing-role",
      "family": "fonts"
    }
  },
  {
    "id": "missing-required-spacing",
    "updates": [
      {
        "op": "delete",
        "path": [
          "tokens",
          "spacing",
          "none"
        ]
      }
    ],
    "expected": {
      "ok": false,
      "reason": "missing-role",
      "family": "spacing"
    }
  },
  {
    "id": "missing-required-radii",
    "updates": [
      {
        "op": "delete",
        "path": [
          "tokens",
          "radii",
          "none"
        ]
      }
    ],
    "expected": {
      "ok": false,
      "reason": "missing-role",
      "family": "radii"
    }
  },
  {
    "id": "missing-required-shadows",
    "updates": [
      {
        "op": "delete",
        "path": [
          "tokens",
          "shadows",
          "none"
        ]
      }
    ],
    "expected": {
      "ok": false,
      "reason": "missing-role",
      "family": "shadows"
    }
  },
  {
    "id": "missing-required-motion",
    "updates": [
      {
        "op": "delete",
        "path": [
          "tokens",
          "motion",
          "none"
        ]
      }
    ],
    "expected": {
      "ok": false,
      "reason": "missing-role",
      "family": "motion"
    }
  },
  {
    "id": "missing-required-breakpoints",
    "updates": [
      {
        "op": "delete",
        "path": [
          "tokens",
          "breakpoints",
          "compact"
        ]
      }
    ],
    "expected": {
      "ok": false,
      "reason": "missing-role",
      "family": "breakpoints"
    }
  },
  {
    "id": "unknown-unqualified",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "colors",
          "accent"
        ],
        "value": "#777777"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "unknown-role",
      "family": "colors"
    }
  },
  {
    "id": "reserved-namespace",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "colors",
          "solace.extra"
        ],
        "value": "#777777"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "reserved-namespace",
      "family": "colors"
    }
  },
  {
    "id": "custom-uppercase",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "colors",
          "Lab.extra"
        ],
        "value": "#777777"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "unknown-role",
      "family": "colors"
    }
  },
  {
    "id": "custom-empty-segment",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "spacing",
          "lab..extra"
        ],
        "value": {
          "unit": "px",
          "value": 8
        }
      }
    ],
    "expected": {
      "ok": false,
      "reason": "unknown-role",
      "family": "spacing"
    }
  },
  {
    "id": "custom-segment25",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "radii",
          "lab.xxxxxxxxxxxxxxxxxxxxxxxxx"
        ],
        "value": {
          "unit": "px",
          "value": 8
        }
      }
    ],
    "expected": {
      "ok": false,
      "reason": "unknown-role",
      "family": "radii"
    }
  },
  {
    "id": "chromatic-color",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "colors",
          "canvas"
        ],
        "value": "#ff0000"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-value",
      "family": "colors"
    }
  },
  {
    "id": "uppercase-color",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "colors",
          "canvas"
        ],
        "value": "#FFFFFF"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-value",
      "family": "colors"
    }
  },
  {
    "id": "alpha-color",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "colors",
          "canvas"
        ],
        "value": "#ffffffff"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-value",
      "family": "colors"
    }
  },
  {
    "id": "short-color",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "colors",
          "canvas"
        ],
        "value": "#fff"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-value",
      "family": "colors"
    }
  },
  {
    "id": "font-unknown-family",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "fonts",
          "body",
          "family"
        ],
        "value": "comic"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-value",
      "family": "fonts"
    }
  },
  {
    "id": "font-extra-key",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "fonts",
          "body",
          "extra"
        ],
        "value": 1
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-value",
      "family": "fonts"
    }
  },
  {
    "id": "font-size-unit",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "fonts",
          "body",
          "size",
          "unit"
        ],
        "value": "em"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-unit",
      "family": "fonts"
    }
  },
  {
    "id": "font-size-low",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "fonts",
          "body",
          "size",
          "value"
        ],
        "value": 0
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "fonts"
    }
  },
  {
    "id": "font-size-high",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "fonts",
          "body",
          "size",
          "value"
        ],
        "value": 513
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "fonts"
    }
  },
  {
    "id": "font-weight-non-step",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "fonts",
          "body",
          "weight"
        ],
        "value": 450
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "fonts"
    }
  },
  {
    "id": "font-weight-low",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "fonts",
          "body",
          "weight"
        ],
        "value": 0
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "fonts"
    }
  },
  {
    "id": "font-weight-string",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "fonts",
          "body",
          "weight"
        ],
        "value": "400"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-value",
      "family": "fonts"
    }
  },
  {
    "id": "font-ratio-unit",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "fonts",
          "body",
          "lineHeight",
          "unit"
        ],
        "value": "px"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-unit",
      "family": "fonts"
    }
  },
  {
    "id": "font-ratio-low",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "fonts",
          "body",
          "lineHeight",
          "value"
        ],
        "value": 0.99
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "fonts"
    }
  },
  {
    "id": "font-ratio-high",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "fonts",
          "body",
          "lineHeight",
          "value"
        ],
        "value": 3.1
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "fonts"
    }
  },
  {
    "id": "surface-missing-foreground",
    "updates": [
      {
        "op": "delete",
        "path": [
          "tokens",
          "surfaces",
          "canvas",
          "foreground"
        ]
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-value",
      "family": "surfaces"
    }
  },
  {
    "id": "surface-raw-color",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "surfaces",
          "canvas",
          "foreground"
        ],
        "value": "#171717"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-value",
      "family": "surfaces"
    }
  },
  {
    "id": "surface-wrong-ref-shape",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "surfaces",
          "canvas",
          "foreground"
        ],
        "value": {
          "kind": "alias",
          "role": "text"
        }
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-value",
      "family": "surfaces"
    }
  },
  {
    "id": "spacing-wrong-unit",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "spacing",
          "medium",
          "unit"
        ],
        "value": "rem"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-unit",
      "family": "spacing"
    }
  },
  {
    "id": "spacing-negative",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "spacing",
          "small",
          "value"
        ],
        "value": -1
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "spacing"
    }
  },
  {
    "id": "spacing-over256",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "spacing",
          "large",
          "value"
        ],
        "value": 257
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "spacing"
    }
  },
  {
    "id": "spacing-nan",
    "updates": [
      {
        "op": "construct",
        "path": [
          "tokens",
          "spacing",
          "small",
          "value"
        ],
        "recipe": "actual JS NaN"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "spacing"
    }
  },
  {
    "id": "spacing-infinity",
    "updates": [
      {
        "op": "construct",
        "path": [
          "tokens",
          "spacing",
          "small",
          "value"
        ],
        "recipe": "actual JS positive Infinity"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "spacing"
    }
  },
  {
    "id": "spacing-negative-zero",
    "updates": [
      {
        "op": "construct",
        "path": [
          "tokens",
          "spacing",
          "none",
          "value"
        ],
        "recipe": "actual JS -0 (Object.is negative zero true)"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "spacing"
    }
  },
  {
    "id": "radii-wrong-unit",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "radii",
          "small",
          "unit"
        ],
        "value": "ms"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-unit",
      "family": "radii"
    }
  },
  {
    "id": "radii-over256",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "radii",
          "large",
          "value"
        ],
        "value": 257
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "radii"
    }
  },
  {
    "id": "shadow-none-extra",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "shadows",
          "none",
          "x"
        ],
        "value": {
          "unit": "px",
          "value": 0
        }
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-value",
      "family": "shadows"
    }
  },
  {
    "id": "shadow-kind",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "shadows",
          "raised",
          "kind"
        ],
        "value": "blur"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-value",
      "family": "shadows"
    }
  },
  {
    "id": "shadow-x-low",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "shadows",
          "raised",
          "x",
          "value"
        ],
        "value": -257
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "shadows"
    }
  },
  {
    "id": "shadow-y-high",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "shadows",
          "raised",
          "y",
          "value"
        ],
        "value": 257
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "shadows"
    }
  },
  {
    "id": "shadow-blur-negative",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "shadows",
          "raised",
          "blur",
          "value"
        ],
        "value": -1
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "shadows"
    }
  },
  {
    "id": "shadow-spread-high",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "shadows",
          "raised",
          "spread",
          "value"
        ],
        "value": 257
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "shadows"
    }
  },
  {
    "id": "motion-wrong-unit",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "motion",
          "standard",
          "duration",
          "unit"
        ],
        "value": "s"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-unit",
      "family": "motion"
    }
  },
  {
    "id": "motion-over5000",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "motion",
          "standard",
          "duration",
          "value"
        ],
        "value": 5001
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "motion"
    }
  },
  {
    "id": "motion-unknown-easing",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "motion",
          "standard",
          "easing"
        ],
        "value": "teleport"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-value",
      "family": "motion"
    }
  },
  {
    "id": "breakpoint-zero",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "breakpoints",
          "compact",
          "value"
        ],
        "value": 0
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "breakpoints"
    }
  },
  {
    "id": "breakpoint-over8192",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "breakpoints",
          "wide",
          "value"
        ],
        "value": 8193
      }
    ],
    "expected": {
      "ok": false,
      "reason": "value-limit",
      "family": "breakpoints"
    }
  },
  {
    "id": "alias-extra-key",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "spacing",
          "lab.gap",
          "extra"
        ],
        "value": true
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-value",
      "family": "spacing"
    }
  },
  {
    "id": "alias-unknown-target",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "colors",
          "lab.quiet"
        ],
        "value": {
          "kind": "alias",
          "role": "lab.unknown"
        }
      }
    ],
    "expected": {
      "ok": false,
      "reason": "unknown-reference",
      "family": "colors"
    }
  },
  {
    "id": "alias-cross-family",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "spacing",
          "lab.gap"
        ],
        "value": {
          "kind": "alias",
          "role": "lab.ink"
        }
      }
    ],
    "expected": {
      "ok": false,
      "reason": "unknown-reference",
      "family": "spacing"
    }
  },
  {
    "id": "surface-unknown-color",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "surfaces",
          "lab.panel",
          "foreground"
        ],
        "value": {
          "kind": "color-ref",
          "role": "lab.unknown"
        }
      }
    ],
    "expected": {
      "ok": false,
      "reason": "unknown-reference",
      "family": "surfaces"
    }
  },
  {
    "id": "shadow-unknown-color",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "shadows",
          "raised",
          "color"
        ],
        "value": {
          "kind": "color-ref",
          "role": "lab.unknown"
        }
      }
    ],
    "expected": {
      "ok": false,
      "reason": "unknown-reference",
      "family": "shadows"
    }
  },
  {
    "id": "alias-self-cycle",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "colors",
          "lab.quiet"
        ],
        "value": {
          "kind": "alias",
          "role": "lab.quiet"
        }
      }
    ],
    "expected": {
      "ok": false,
      "reason": "alias-cycle",
      "family": "colors"
    }
  },
  {
    "id": "alias-two-cycle",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "colors",
          "lab.ink"
        ],
        "value": {
          "kind": "alias",
          "role": "lab.quiet"
        }
      },
      {
        "op": "set",
        "path": [
          "tokens",
          "colors",
          "lab.quiet"
        ],
        "value": {
          "kind": "alias",
          "role": "lab.ink"
        }
      }
    ],
    "expected": {
      "ok": false,
      "reason": "alias-cycle",
      "family": "colors"
    }
  },
  {
    "id": "alias-depth17",
    "updates": [
      {
        "op": "add-color-alias-chain",
        "startIndex": 0,
        "count": 17,
        "namePattern": "lab.chainNN",
        "lastTarget": "lab.ink"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "alias-depth",
      "family": "colors"
    }
  },
  {
    "id": "missing-role-priority",
    "updates": [
      {
        "op": "delete",
        "path": [
          "tokens",
          "colors",
          "canvas"
        ]
      },
      {
        "op": "set",
        "path": [
          "tokens",
          "colors",
          "accent"
        ],
        "value": "#777777"
      },
      {
        "op": "set",
        "path": [
          "tokens",
          "fonts",
          "body",
          "family"
        ],
        "value": "comic"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "missing-role",
      "family": "colors"
    }
  },
  {
    "id": "family-order",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "colors",
          "canvas"
        ],
        "value": "#ff0000"
      },
      {
        "op": "set",
        "path": [
          "tokens",
          "motion",
          "standard",
          "easing"
        ],
        "value": "teleport"
      }
    ],
    "expected": {
      "ok": false,
      "reason": "invalid-value",
      "family": "colors"
    }
  }
] as const satisfies readonly Negative[];

function assert(condition: unknown, message: string): asserts condition {
  if (!condition) throw new Error(message);
}
function record(value: unknown): R {
  assert(typeof value === "object" && value !== null && !Array.isArray(value), "fixture recipe object");
  return value as R;
}
function objectAt(root: unknown, path: readonly string[]): R {
  let node = root;
  for (const key of path) node = record(node)[key];
  return record(node);
}
function parentAt(root: unknown, path: readonly string[]): [R, string] {
  assert(path.length > 0, "fixture recipe member");
  const key = path[path.length - 1];
  assert(key !== undefined, "fixture key");
  return [objectAt(root,path.slice(0,-1)), key];
}
function cloneData(value: unknown, order: "sorted" | "reverse" = "sorted", nullProto = false): unknown {
  if (value === null || typeof value !== "object") return value;
  assert(!Array.isArray(value), "known independent fixture contains records only");
  const from = record(value);
  const to: R = nullProto ? Object.create(null) as R : {};
  const keys = Object.keys(from).sort();
  if (order === "reverse") keys.reverse();
  for (const key of keys) to[key] = cloneData(from[key],order,nullProto);
  return to;
}
function canonical(value: unknown): string {
  const result = JSON.stringify(cloneData(value));
  assert(typeof result === "string", "fixture canonical data serializable");
  return result;
}
function exactFrozen(actual: unknown, expected: unknown, original?: unknown): void {
  assert(JSON.stringify(actual) === canonical(expected), "exact candidate canonical ordered JSON differs");
  const inspect = (got: unknown, input: unknown): void => {
    if (got === null || typeof got !== "object") return;
    assert(Object.isFrozen(got), "candidate output is not deeply frozen");
    if (typeof input === "object" && input !== null) assert(got !== input, "candidate reused input record");
    const row = record(got);
    for (const name of Object.keys(row)) inspect(row[name],typeof input === "object" && input !== null ? record(input)[name] : undefined);
  };
  inspect(actual,original);
}
let accessorCalls = 0;
function installGetter(target: R,key: string): void {
  Object.defineProperty(target,key,{ enumerable:true,configurable:true,get() { accessorCalls++; throw new Error("fixture getter invoked"); } });
}
function constructValue(root: unknown, path: readonly string[], recipe: string): unknown {
  switch (recipe) {
    case "null": return null;
    case "[]": return path.length === 0 ? [] : updateSet(root,path,[]);
    case "function payload": return () => { throw new Error("fixture function invoked"); };
    case "function": return updateSet(root,path,() => { throw new Error("fixture function invoked"); });
    case "Date instance": return path.length === 0 ? new Date(0) : updateSet(root,path,new Date(0));
    case "nonplain custom prototype object with same own data": return Object.assign(Object.create({ synthetic: true }) as R,record(root));
    case "own enumerable getter throwing/sentinel; getter calls must remain zero":
    case "own enumerable getter spy; getter calls zero":
    case "own enumerable getter spy; calls zero": {
      const [p,k] = parentAt(root,path); installGetter(p,k); return root;
    }
    case "add own symbol property": {
      Object.defineProperty(objectAt(root,path),Symbol("synthetic"),{enumerable:true,value:1}); return root;
    }
    case "same id defined own non-enumerable data descriptor": {
      const [p,k] = parentAt(root,path); Object.defineProperty(p,k,{enumerable:false,configurable:true,writable:true,value:p[k]}); return root;
    }
    case "actual JS NaN": return updateSet(root,path,Number.NaN);
    case "actual JS positive Infinity": return updateSet(root,path,Number.POSITIVE_INFINITY);
    case "actual JS -0 (Object.is negative zero true)": return updateSet(root,path,-0);
    default: throw new Error("unknown independent constructor recipe");
  }
}
function updateSet(root: unknown,path: readonly string[],value: unknown): unknown {
  if (path.length === 0) return value;
  const [p,k] = parentAt(root,path); p[k] = value; return root;
}
function apply(base: unknown, updates: readonly Update[]): unknown {
  let root = cloneData(base);
  for (const u of updates) {
    switch (u.op) {
      case "set": root = updateSet(root,u.path,cloneData(u.value)); break;
      case "delete": { const [p,k] = parentAt(root,u.path); delete p[k]; break; }
      case "construct": root = constructValue(root,u.path,u.recipe); break;
      case "reverse-own-data-key-order-recursively": root = cloneData(root,"reverse"); break;
      case "plain-null-prototype-recursively": root = cloneData(root,"sorted",true); break;
      case "add-color-alias-chain": {
        assert(u.namePattern==="lab.chainNN","exact chain recipe");
        const colors = objectAt(root,["tokens","colors"]);
        for(let offset=0;offset<u.count;offset++) {
          const n=u.startIndex+offset;
          const key="lab.chain"+String(n).padStart(2,"0");
          assert(!Object.hasOwn(colors,key),"fresh chain key");
          colors[key]={kind:"alias",role:offset===u.count-1 ? u.lastTarget : "lab.chain"+String(n+1).padStart(2,"0")};
        }
        break;
      }
      case "fill-families-to-count": {
        assert(u.rolePattern==="lab.extraNNN","exact extent recipe");
        for(const [family,count] of Object.entries(u.counts)) {
          const row=objectAt(root,["tokens",family]);
          assert(Object.hasOwn(u.template,family),"exact extent template");
          for(let i=0;Object.keys(row).length<count;i++) {
            const key="lab.extra"+String(i).padStart(3,"0");
            assert(!Object.hasOwn(row,key),"fresh extent key");
            row[key]=cloneData(u.template[family]);
          }
          assert(Object.keys(row).length===count,"exact requested extent");
        }
        break;
      }
      case "after-success-mutate-author-input": break;
    }
  }
  return root;
}
function assertRefusal(actual: unknown, expected: Negative["expected"]): void {
  assert(canonical(actual) === canonical(expected),"exact refusal envelope differs");
}
const uncheckedDefine = defineTheme as unknown as (data: unknown) => unknown;
assert(canonical(themeFixture) === originalCanonicalJson,"literal owner fixture differs from independent canonical bank");
assert(canonical(originalCanonicalData) === originalCanonicalJson,"independent canonical data bytes differ");
assert(originalCanonicalJson.length===2577,"original canonical ASCII byte count");
assert(JSON.stringify(authoredTheme)===originalCanonicalJson,"actual typed authoring canonical mismatch");
exactFrozen(authoredTheme,originalCanonicalData,themeFixture);

for(const row of positives) {
  accessorCalls=0;
  const input=apply(themeFixture,row.updates), expected=apply(originalCanonicalData,row.updates);
  const result=validateThemeData(input);
  assert(result.ok,row.id+" data refused");
  exactFrozen(result.data,expected,input);
  const typed=uncheckedDefine(input);
  exactFrozen(typed,expected,input);
  const jsonText=canonical(input);
  const decoded:unknown=JSON.parse(jsonText);
  const json=validateThemeData(decoded);
  assert(json.ok,row.id+" JSON data refused");
  exactFrozen(json.data,expected,decoded);
  assert(JSON.stringify(result.data)===JSON.stringify(typed) && JSON.stringify(result.data)===JSON.stringify(json.data),row.id+" typed/data mismatch");
  if(row.id==="input-copy-and-immutability") {
    const before=JSON.stringify(result.data);
    assert(!Object.isFrozen(input),"author input improperly frozen");
    for(const u of row.updates) if(u.op==="after-success-mutate-author-input") {
      for(const change of u.changes) updateSet(input,change.path,cloneData(change.value));
    }
    assert(canonical(input)!==before,"author input mutations did not occur");
    assert(JSON.stringify(result.data)===before && JSON.stringify(typed)===before,"author input mutation drifted output");
    try { objectAt(result.data,["tokens","colors"])["canvas"]="#000000"; } catch { /* strict assignment can refuse */ }
    assert(JSON.stringify(result.data)===before,"attempted immutable output write changed result");
  }
  assert(accessorCalls===0,"unexpected fixture accessor");
  const actualTokens=objectAt(result.data,["tokens"]);
  const extent=Object.fromEntries(Object.entries(actualTokens).map(([f,v])=>[f,Object.keys(record(v)).length]));
  console.log("THEMES002_POSITIVE",row.id,JSON.stringify(extent),JSON.stringify(result.data));
}

for(const row of negatives) {
  accessorCalls=0;
  const input=apply(themeFixture,row.updates);
  const result=validateThemeData(input);
  assertRefusal(result,row.expected);
  assert(accessorCalls===0,row.id+" data validator invoked accessor");
  let thrown=false;
  try { uncheckedDefine(input); } catch (error) {
    assert(error instanceof ThemeValidationError,row.id+" wrong authoring rejection class");
    const detail=error.family===undefined ? {ok:false,reason:error.reason} : {ok:false,reason:error.reason,family:error.family};
    assertRefusal(detail,row.expected);
    thrown=true;
  }
  assert(thrown,row.id+" trusted authoring unexpectedly accepted");
  assert(accessorCalls===0,row.id+" authoring invoked accessor");
  console.log("THEMES002_NEGATIVE",row.id,JSON.stringify(result),"getterCalls="+accessorCalls);
}
assert(positives.length===10 && negatives.length===86,"exact independent bank case count");
console.log("THEMES002_TERMINAL",JSON.stringify({positive:positives.length,negative:negatives.length}));

// Independently sealed prospective exact end-of-input controls; original bank untouched.
const lexicalSupplement = [
  {
    "id": "terminal-lf-identity",
    "updates": [
      {
        "op": "set",
        "path": [
          "id"
        ],
        "value": "lab.preview\n"
      }
    ],
    "inputValueUtf8Hex": "6c61622e707265766965770a",
    "expected": {
      "ok": false,
      "reason": "invalid-identity"
    }
  },
  {
    "id": "terminal-lf-custom-role",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "colors",
          "lab.extra\n"
        ],
        "value": "#777777"
      }
    ],
    "inputRoleUtf8Hex": "6c61622e65787472610a",
    "expected": {
      "ok": false,
      "reason": "unknown-role",
      "family": "colors"
    }
  },
  {
    "id": "terminal-lf-gray-color",
    "updates": [
      {
        "op": "set",
        "path": [
          "tokens",
          "colors",
          "canvas"
        ],
        "value": "#777777\n"
      }
    ],
    "inputValueUtf8Hex": "233737373737370a",
    "expected": {
      "ok": false,
      "reason": "invalid-value",
      "family": "colors"
    }
  }
] as const;

for (const row of lexicalSupplement) {
  accessorCalls=0;
  const u=row.updates[0];
  const literal="inputValueUtf8Hex" in row ? u.value : u.path[u.path.length-1];
  assert(typeof literal==="string","exact supplemental literal");
  const bytes=Array.from(literal,character=>{
    const n=character.charCodeAt(0); assert(n<=0x7f,"ASCII fixture");
    return n.toString(16).padStart(2,"0");
  }).join("");
  assert(bytes===("inputValueUtf8Hex" in row?row.inputValueUtf8Hex:row.inputRoleUtf8Hex),"exact terminal LF fixture bytes");
  const input=apply(themeFixture,row.updates);
  const result=validateThemeData(input);
  assertRefusal(result,row.expected);
  let thrown=false;
  try { uncheckedDefine(input); } catch(error) {
    assert(error instanceof ThemeValidationError,row.id+" wrong authoring rejection class");
    const detail=error.family===undefined?{ok:false,reason:error.reason}:{ok:false,reason:error.reason,family:error.family};
    assertRefusal(detail,row.expected);
    thrown=true;
  }
  assert(thrown && accessorCalls===0,row.id+" authoring refusal or getter mismatch");
  console.log("THEMES002_SUPPLEMENT_NEGATIVE",row.id,bytes,JSON.stringify(result));
}
assert(lexicalSupplement.length===3,"exact separate lexical supplement");
console.log("THEMES002_SUPPLEMENT_TERMINAL",JSON.stringify({negative:lexicalSupplement.length}));
