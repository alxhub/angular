# /out/switch.component.ngtypecheck.ts
```ts
/**
 * TCB for /switch.component.ts
 * @generated
 */

import * as i0 from './switch.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.SwitchComponent) {
  if (true) {
    switch (this.x /*110,111*/ /*110,111*/) {
      default:
      case 1 /*131,132*/:
        break;
      case 2 /*145,146*/:
        break;
    }
    switch (this.x /*167,168*/ /*167,168*/) {
      case 1 /*179,180*/:
      case 2 /*189,190*/:
        break;
      case 3 /*203,204*/:
        break;
      default:
        break;
    }
    switch (this.x /*248,249*/ /*248,249*/) {
      case 1 /*260,261*/:
        break;
      case 2 /*276,277*/:
        break;
      default:
        const tcbExhaustive_t1: never = this.x /*248,249*/; /*248,249*/
    }
  }
}

```

# /out/switch.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function SwitchComponent_Case_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'X');
  }
}
function SwitchComponent_Case_1_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'Y');
  }
}
function SwitchComponent_Case_2_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'A');
  }
}
function SwitchComponent_Case_3_Template(rf: number, ctx: any): any {}
function SwitchComponent_Case_4_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'D');
  }
}
function SwitchComponent_Case_5_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'one');
  }
}
function SwitchComponent_Case_6_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'two');
  }
}

export class SwitchComponent {
  x: 1 | 2 | 3 = 1;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<SwitchComponent, never> = function SwitchComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || SwitchComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    SwitchComponent,
    'app-switch',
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
      type: SwitchComponent,
      selectors: [['app-switch']],
      decls: 7,
      vars: 3,
      template: function SwitchComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵconditionalCreate(0, SwitchComponent_Case_0_Template, 1, 0)(
            1,
            SwitchComponent_Case_1_Template,
            1,
            0,
          );
          i0.ɵɵconditionalCreate(2, SwitchComponent_Case_2_Template, 1, 0)(
            3,
            SwitchComponent_Case_3_Template,
            0,
            0,
          )(4, SwitchComponent_Case_4_Template, 1, 0);
          i0.ɵɵconditionalCreate(5, SwitchComponent_Case_5_Template, 1, 0)(
            6,
            SwitchComponent_Case_6_Template,
            1,
            0,
          );
        }
        if (rf & 2) {
          let tmp_0_0;
          let tmp_1_0;
          let tmp_2_0;
          i0.ɵɵconditional((tmp_0_0 = ctx.x) === 1 ? 0 : tmp_0_0 === 2 ? 1 : 0);
          i0.ɵɵadvance(2);
          i0.ɵɵconditional((tmp_1_0 = ctx.x) === 1 ? 2 : tmp_1_0 === 2 ? 2 : tmp_1_0 === 3 ? 3 : 4);
          i0.ɵɵadvance(3);
          i0.ɵɵconditional((tmp_2_0 = ctx.x) === 1 ? 5 : tmp_2_0 === 2 ? 6 : -1);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        SwitchComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-switch',
                template: `
    @switch (x) { @default @case (1) {X} @case (2) {Y} }
    @switch (x) { @case (1) @case (2) {A} @case (3) {} <!-- c --> @default {D} }
    @switch (x) { @case (1) {one} @case (2) {two} @default never; }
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
    i0.ɵsetClassDebugInfo(SwitchComponent, {
      className: 'SwitchComponent',
      filePath: 'switch.component.ts',
      lineNumber: 12,
    });
})();

```