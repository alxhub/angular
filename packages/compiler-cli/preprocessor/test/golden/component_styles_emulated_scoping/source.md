# /app/card.component.ts
```ts
import { Component } from '@angular/core';

@Component({
  selector: 'app-card',
  template: '<div class="title">Card</div><ul class="list"><li class="item">One</li></ul>',
  styles: [
    `
    /* A private note that must not leak into the bundle. */
    :host {
      display: block;
      --accent: rebeccapurple;
    }
    :host(.active) > .title,
    :host(:not(.disabled)) .item {
      color: var(--accent);
    }
    :host-context(.dark) .title,
    :host-context(body.rtl, .ltr) {
      background: var(--global--surface, black);
    }
    .list > li + li ~ .item:not(.disabled):hover::before {
      content: "{;}";
    }
    :where(.a, :host .b) :is(.c > .d) {
      margin: 0;
    }
    .parent ::ng-deep .child,
    :host /deep/ .legacy,
    .x >>> .y {
      color: blue;
    }
    a[href^="http"][data-label="a b"],
    li:nth-child(2n + 1),
    .esc\\:colon {
      color: green;
    }
    .card {
      padding: 1em;
      .inner {
        margin: 0;
      }
      &:hover {
        outline: 1px solid;
      }
    }
    `,
    `
    @media (min-width: 600px) {
      .title { font-size: 2em; }
      :host { padding: 1em; }
    }
    @supports (display: grid) {
      .grid { display: grid; }
    }
    @container sidebar (min-width: 400px) {
      .card { padding: 0; }
    }
    @layer base {
      .title { margin: 0; }
    }
    @keyframes fade {
      from { opacity: 0; }
      to { opacity: 1; }
    }
    @-webkit-keyframes "slide in" {
      to { transform: translateX(0); }
    }
    .title {
      animation: fade 1s ease-in, external-spin 2s infinite;
      -webkit-animation-name: "slide in", other;
    }
    @font-face {
      font-family: "Ünïcode Sans";
      src: url(font.woff2);
    }
    .ünïcode::after {
      content: "→ ✓";
    }
    /*# sourceMappingURL=data:application/json;base64,e30= */
    `,
  ],
})
export class CardComponent {}
```

# /tsconfig.json
```json
{
  "compilerOptions": {
    "target": "ES2022",
    "module": "ES2022",
    "moduleResolution": "node"
  },
  "files": [
    "app/card.component.ts"
  ]
}
```
