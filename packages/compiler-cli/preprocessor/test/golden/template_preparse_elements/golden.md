# /out/preparse.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class PreparseComponent {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<PreparseComponent, never> =
    function PreparseComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || PreparseComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    PreparseComponent,
    'app-preparse',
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
      type: PreparseComponent,
      selectors: [['app-preparse']],
      decls: 9,
      vars: 0,
      consts: [
        [
          'rel',
          'stylesheet',
          'href',
          i0.ɵɵtrustConstantResourceUrl`https://example.com/remote.css`,
        ],
      ],
      template: function PreparseComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelement(0, 'link', 0);
          i0.ɵɵelementStart(1, 'pre');
          i0.ɵɵtext(2, 'line');
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(3, 'textarea');
          i0.ɵɵtext(4, 'text');
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(5, 'listing');
          i0.ɵɵtext(6, 'listed');
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(7, 'pre');
          i0.ɵɵtext(8, '\ntwo');
          i0.ɵɵelementEnd();
        }
      },
      styles: [
        '.from-link[_ngcontent-%COMP%] { color: purple; }',
        '.from-decorator[_ngcontent-%COMP%] { color: blue; }',
        '.from-template[_ngcontent-%COMP%] { color: red; }',
      ],
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        PreparseComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-preparse',
                template: `<script>alert(1)</script><style>.from-template { color: red; }</style><link rel="stylesheet" href="./extra.css"><link rel="stylesheet" href="https://example.com/remote.css">
<pre>
line</pre><textarea>
text</textarea><listing>
listed</listing><pre>

two</pre>`,
                standalone: true,
                styles: [
                  '.from-link { color: purple; }',
                  '.from-decorator { color: blue; }',
                  '.from-template { color: red; }',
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
    i0.ɵsetClassDebugInfo(PreparseComponent, {
      className: 'PreparseComponent',
      filePath: 'preparse.component.ts',
      lineNumber: 15,
    });
})();

export class PreparseNoStylesComponent {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<PreparseNoStylesComponent, never> =
    function PreparseNoStylesComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || PreparseNoStylesComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    PreparseNoStylesComponent,
    'app-preparse-nostyles',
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
      type: PreparseNoStylesComponent,
      selectors: [['app-preparse-nostyles']],
      decls: 2,
      vars: 0,
      template: function PreparseNoStylesComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementStart(0, 'div');
          i0.ɵɵtext(1, 'text');
          i0.ɵɵelementEnd();
        }
      },
      styles: ['.only-template[_ngcontent-%COMP%] { color: green; }'],
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        PreparseNoStylesComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-preparse-nostyles',
                template: `<div><style>.only-template { color: green; }</style>text</div>`,
                standalone: true,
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
    i0.ɵsetClassDebugInfo(PreparseNoStylesComponent, {
      className: 'PreparseNoStylesComponent',
      filePath: 'preparse.component.ts',
      lineNumber: 22,
    });
})();

```