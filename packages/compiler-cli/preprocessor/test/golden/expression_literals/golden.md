# /out/literals.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class LiteralsComponent {
  x = 1;
  y = 2;
  tag = (s: TemplateStringsArray, ...v: unknown[]) => s.raw.join('');
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<LiteralsComponent, never> =
    function LiteralsComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || LiteralsComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    LiteralsComponent,
    'app-literals',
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
      type: LiteralsComponent,
      selectors: [['app-literals']],
      decls: 16,
      vars: 16,
      consts: [[3, 'title']],
      template: function LiteralsComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelement(0, 'span', 0)(1, 'span', 0)(2, 'span', 0)(3, 'span', 0)(4, 'span', 0)(
            5,
            'span',
            0,
          )(6, 'span', 0)(7, 'span', 0)(8, 'span', 0)(9, 'span', 0)(10, 'span', 0)(11, 'span', 0)(
            12,
            'span',
            0,
          )(13, 'span', 0)(14, 'span', 0)(15, 'span', 0);
        }
        if (rf & 2) {
          i0.ɵɵproperty('title', Infinity);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', -Infinity);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', 1e21);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', 1.5e-7);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', 0.000001);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', 123456789012345680000);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', 0.1 + 0.2);
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', '\u2028x');
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', '\u00E9A');
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', 'a\fb\vc');
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', '0');
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', 'q\'"');
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', 'tab\tnl\nend');
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', `a\\b $\{y} \`q\` ${ctx.x}`);
          i0.ɵɵadvance();
          i0.ɵɵproperty(
            'title',
            `A
0`,
          );
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.tag`x\\y${ctx.x}`);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        LiteralsComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-literals',
                template: `
    <span [title]="1e400"></span>
    <span [title]="-1e400"></span>
    <span [title]="1e21"></span>
    <span [title]="1.5e-7"></span>
    <span [title]="0.000001"></span>
    <span [title]="123456789012345680000"></span>
    <span [title]="0.1 + 0.2"></span>
    <span [title]="'\\u2028x'"></span>
    <span [title]="'\\u00e9\\u0041'"></span>
    <span [title]="'a\\fb\\vc'"></span>
    <span [title]="'\\0'"></span>
    <span [title]="'\\q\\'\\&quot;'"></span>
    <span [title]="'tab\\tnl\\nend'"></span>
    <span [title]="\`a\\\\b \\\${y} \\\`q\\\` \${x}\`"></span>
    <span [title]="\`\\u0041\\n\\0\`"></span>
    <span [title]="tag\`x\\\\y\${x}\`"></span>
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
    i0.ɵsetClassDebugInfo(LiteralsComponent, {
      className: 'LiteralsComponent',
      filePath: 'literals.component.ts',
      lineNumber: 25,
    });
})();

```