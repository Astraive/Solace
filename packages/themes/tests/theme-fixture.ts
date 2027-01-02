/** Original synthetic authoring fixture; accepted stock UI color data is read only in this test. */
import { SEMANTIC_THEMES } from "../../ui/src/token-data";
import { defineTheme } from "../src/define-theme";

export const themeFixture = {
  version: 1,
  id: "lab.preview",
  tokens: {
    colors: {
      ...SEMANTIC_THEMES.light,
      "lab.ink": "#777777",
      "lab.quiet": {"kind": "alias", "role": "lab.ink"},
    },
    surfaces: {
      "canvas": {
        "background": {
          "kind": "color-ref",
          "role": "canvas"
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
      "panel": {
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
      "raised": {
        "background": {
          "kind": "color-ref",
          "role": "surface-raised"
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
      "solid": {
        "background": {
          "kind": "color-ref",
          "role": "solid-surface"
        },
        "foreground": {
          "kind": "color-ref",
          "role": "solid-text"
        },
        "border": {
          "kind": "color-ref",
          "role": "border"
        }
      },
      "lab.panel": {
        "background": {
          "kind": "color-ref",
          "role": "surface"
        },
        "foreground": {
          "kind": "color-ref",
          "role": "lab.quiet"
        },
        "border": {
          "kind": "color-ref",
          "role": "border"
        }
      }
    },
    fonts: {
      "body": {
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
      "mono": {
        "family": "system-mono",
        "size": {
          "unit": "px",
          "value": 13
        },
        "weight": 400,
        "lineHeight": {
          "unit": "ratio",
          "value": 1.5
        }
      },
      "lab.reading": {
        "family": "system-serif",
        "size": {
          "unit": "px",
          "value": 16
        },
        "weight": 500,
        "lineHeight": {
          "unit": "ratio",
          "value": 1.6
        }
      }
    },
    spacing: {
      "none": {
        "unit": "px",
        "value": 0
      },
      "small": {
        "unit": "px",
        "value": 4
      },
      "medium": {
        "unit": "px",
        "value": 8
      },
      "large": {
        "unit": "px",
        "value": 16
      },
      "lab.gap": {
        "kind": "alias",
        "role": "medium"
      }
    },
    radii: {
      "none": {
        "unit": "px",
        "value": 0
      },
      "small": {
        "unit": "px",
        "value": 2
      },
      "medium": {
        "unit": "px",
        "value": 4
      },
      "large": {
        "unit": "px",
        "value": 8
      },
      "lab.edge": {
        "kind": "alias",
        "role": "small"
      }
    },
    shadows: {
      "none": {
        "kind": "none"
      },
      "raised": {
        "kind": "shadow",
        "x": {
          "unit": "px",
          "value": 0
        },
        "y": {
          "unit": "px",
          "value": 2
        },
        "blur": {
          "unit": "px",
          "value": 4
        },
        "spread": {
          "unit": "px",
          "value": 0
        },
        "color": {
          "kind": "color-ref",
          "role": "border"
        }
      },
      "lab.lift": {
        "kind": "alias",
        "role": "raised"
      }
    },
    motion: {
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
      },
      "lab.pause": {
        "duration": {
          "unit": "ms",
          "value": 240
        },
        "easing": "linear"
      }
    },
    breakpoints: {
      "compact": {
        "unit": "px",
        "value": 480
      },
      "wide": {
        "unit": "px",
        "value": 1024
      },
      "lab.compact": {
        "kind": "alias",
        "role": "compact"
      }
    },
  },
} as const;

export const authoredTheme = defineTheme(themeFixture);
