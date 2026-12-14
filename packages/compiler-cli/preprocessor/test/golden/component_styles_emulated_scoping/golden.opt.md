# /out/app/card.component.ngtypecheck.ts
```ts
/**
 * TCB for /app/card.component.ts
 * @generated
 */

import * as i0 from './card.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.CardComponent) {
  if (true) {
  }
}

```

# /out/app/card.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class CardComponent {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<CardComponent, never> = function CardComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || CardComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    CardComponent,
    'app-card',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineComponent({
      type: CardComponent,
      selectors: [['app-card']],
      decls: 5,
      vars: 0,
      consts: [
        [1, 'title'],
        [1, 'list'],
        [1, 'item'],
      ],
      template: function CardComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElementStart(0, 'div', 0);
          i0.ɵɵtext(1, 'Card');
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementStart(2, 'ul', 1)(3, 'li', 2);
          i0.ɵɵtext(4, 'One');
          i0.ɵɵdomElementEnd()();
        }
      },
      styles: [
        '\n    [_nghost-%COMP%] {\n      display: block;\n      --%NS%accent: rebeccapurple;\n    }\n    .active[_nghost-%COMP%]    > .title[_ngcontent-%COMP%], \n   [_nghost-%COMP%]:not(.disabled)   .item[_ngcontent-%COMP%] {\n      color: var(--%NS%accent);\n    }\n    .dark[_nghost-%COMP%]   .title[_ngcontent-%COMP%], .dark   [_nghost-%COMP%]   .title[_ngcontent-%COMP%], \n   body.rtl[_nghost-%COMP%], body.rtl   [_nghost-%COMP%], .ltr[_nghost-%COMP%], .ltr   [_nghost-%COMP%] {\n      background: var(--surface, black);\n    }\n    .list[_ngcontent-%COMP%]    > li[_ngcontent-%COMP%]    + li[_ngcontent-%COMP%]    ~ .item[_ngcontent-%COMP%]:not(.disabled):hover::before {\n      content: "{;}";\n    }\n    :where(.a[_ngcontent-%COMP%], [_nghost-%COMP%]   .b[_ngcontent-%COMP%])   :is(.c[_ngcontent-%COMP%]    > .d[_ngcontent-%COMP%]) {\n      margin: 0;\n    }\n    .parent[_ngcontent-%COMP%]     .child, \n   [_nghost-%COMP%]     .legacy, \n   .x[_ngcontent-%COMP%]     .y {\n      color: blue;\n    }\n    a[href^="http"][data-label="a b"][_ngcontent-%COMP%], \n   li[_ngcontent-%COMP%]:nth-child(2n + 1), \n   .esc\\:colon[_ngcontent-%COMP%] {\n      color: green;\n    }\n    .card[_ngcontent-%COMP%] {\n      padding: 1em;\n      .inner[_ngcontent-%COMP%] {\n        margin: 0;\n      }\n      &[_ngcontent-%COMP%]:hover {\n        outline: 1px solid;\n      }\n    }',
        '@media (min-width: 600px) {\n      .title[_ngcontent-%COMP%] { font-size: 2em; }\n      [_nghost-%COMP%] { padding: 1em; }\n    }\n    @supports (display: grid) {\n      .grid[_ngcontent-%COMP%] { display: grid; }\n    }\n    @container sidebar (min-width: 400px) {\n      .card[_ngcontent-%COMP%] { padding: 0; }\n    }\n    @layer base {\n      .title[_ngcontent-%COMP%] { margin: 0; }\n    }\n    @keyframes _ngcontent-%COMP%_fade {\n      from { opacity: 0; }\n      to { opacity: 1; }\n    }\n    @-webkit-keyframes "_ngcontent-%COMP%_slide in" {\n      to { transform: translateX(0); }\n    }\n    .title[_ngcontent-%COMP%] {\n      animation: _ngcontent-%COMP%_fade 1s ease-in, external-spin 2s infinite;\n      -webkit-animation-name: "_ngcontent-%COMP%_slide in", other;\n    }\n    @font-face {\n      font-family: "\u00DCn\u00EFcode Sans";\n      src: url(font.woff2);\n    }\n    .\u00FCn\u00EFcode[_ngcontent-%COMP%]::after {\n      content: "\u2192 \u2713";\n    }\n    /*# sourceMappingURL=data:application/json;base64,e30= */',
      ],
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        CardComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-card',
                template:
                  '<div class="title">Card</div><ul class="list"><li class="item">One</li></ul>',
                styles: [
                  '\n    /* A private note that must not leak into the bundle. */\n    :host {\n      display: block;\n      --accent: rebeccapurple;\n    }\n    :host(.active) > .title,\n    :host(:not(.disabled)) .item {\n      color: var(--accent);\n    }\n    :host-context(.dark) .title,\n    :host-context(body.rtl, .ltr) {\n      background: var(--global--surface, black);\n    }\n    .list > li + li ~ .item:not(.disabled):hover::before {\n      content: "{;}";\n    }\n    :where(.a, :host .b) :is(.c > .d) {\n      margin: 0;\n    }\n    .parent ::ng-deep .child,\n    :host /deep/ .legacy,\n    .x >>> .y {\n      color: blue;\n    }\n    a[href^="http"][data-label="a b"],\n    li:nth-child(2n + 1),\n    .esc\\:colon {\n      color: green;\n    }\n    .card {\n      padding: 1em;\n      .inner {\n        margin: 0;\n      }\n      &:hover {\n        outline: 1px solid;\n      }\n    }\n    ',
                  '\n    @media (min-width: 600px) {\n      .title { font-size: 2em; }\n      :host { padding: 1em; }\n    }\n    @supports (display: grid) {\n      .grid { display: grid; }\n    }\n    @container sidebar (min-width: 400px) {\n      .card { padding: 0; }\n    }\n    @layer base {\n      .title { margin: 0; }\n    }\n    @keyframes fade {\n      from { opacity: 0; }\n      to { opacity: 1; }\n    }\n    @-webkit-keyframes "slide in" {\n      to { transform: translateX(0); }\n    }\n    .title {\n      animation: fade 1s ease-in, external-spin 2s infinite;\n      -webkit-animation-name: "slide in", other;\n    }\n    @font-face {\n      font-family: "\u00DCn\u00EFcode Sans";\n      src: url(font.woff2);\n    }\n    .\u00FCn\u00EFcode::after {\n      content: "\u2192 \u2713";\n    }\n    /*# sourceMappingURL=data:application/json;base64,e30= */\n    ',
                ],
              },
            ],
          },
        ],
        null,
        null,
      );
  }
}
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(CardComponent, {
      className: 'CardComponent',
      filePath: 'app/card.component.ts',
      lineNumber: 83,
    });
})();

```