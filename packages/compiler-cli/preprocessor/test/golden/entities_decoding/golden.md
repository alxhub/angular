# /out/entities.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class EntitiesComponent {
  a = 1;
  b = 2;
  x = true;
  y = true;
  z = 'z';
  name = 'n';
  label = 'l';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<EntitiesComponent, never> =
    function EntitiesComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || EntitiesComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    EntitiesComponent,
    'app-entities',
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
      type: EntitiesComponent,
      selectors: [['app-entities']],
      decls: 13,
      vars: 7,
      consts: [[3, 'title']],
      template: function EntitiesComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementStart(0, 'p');
          i0.ɵɵtext(1);
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(2, 'p');
          i0.ɵɵtext(3);
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(4, 'p');
          i0.ɵɵtext(5, '\u00A9 \u2026 \u00BD \u2233 \uD83D\uDE00 \u00A9 \u2242\u0338');
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(6, 'p');
          i0.ɵɵtext(7, 'a & b &unknownish c; &amp d');
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(8, 'p', 0);
          i0.ɵɵtext(9);
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(10, 'textarea');
          i0.ɵɵtext(11, 'x <');
          i0.ɵɵtext(12, ' y');
          i0.ɵɵelementEnd();
        }
        if (rf & 2) {
          i0.ɵɵadvance();
          i0.ɵɵtextInterpolate(ctx.a < ctx.b);
          i0.ɵɵadvance(2);
          i0.ɵɵtextInterpolate2('', ctx.x ? '\u00A0' : '', '|', ctx.y && ctx.z);
          i0.ɵɵadvance(5);
          i0.ɵɵproperty('title', i0.ɵɵinterpolate1('\u00AB', ctx.name, '\u00BB'));
          i0.ɵɵattribute('aria-label', ctx.label + '\u2192');
          i0.ɵɵadvance();
          i0.ɵɵtextInterpolate('>');
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        EntitiesComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-entities',
                template: `
    <p>{{ a &lt; b }}</p>
    <p>{{ x ? '&nbsp;' : '' }}|{{ y &amp;&amp; z }}</p>
    <p>&copy; &hellip; &frac12; &CounterClockwiseContourIntegral; &#x1F600; &#169; &NotEqualTilde;</p>
    <p>a & b &unknownish c; &amp d</p>
    <p title="&laquo;{{ name }}&raquo;" [attr.aria-label]="label + '&rarr;'">{{ '&gt;' }}</p>
    <textarea>x &lt; y</textarea>
  `,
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
    i0.ɵsetClassDebugInfo(EntitiesComponent, {
      className: 'EntitiesComponent',
      filePath: 'entities.component.ts',
      lineNumber: 15,
    });
})();

```