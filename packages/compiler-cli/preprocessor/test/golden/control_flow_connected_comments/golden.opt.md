# /out/connected.component.ngtypecheck.ts
```ts
/**
 * TCB for /connected.component.ts
 * @generated
 */

import * as i0 from './connected.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.ConnectedComponent) {
  if (true) {
    if (this.a /*109,110*/ /*109,110*/) {
    } else if (this.b /*137,138*/ /*137,138*/) {
    } else {
    }
    for (const _t1 /*189,193*/ of this.items /*197,202*/ /*197,202*/! /*197,202*/) {
      '' + _t1 /*223,227*/;
      _t1 /*210,214*/;
    }
  }
}

/*tcb2*/
function _tcb2(this: i0.ConnectedPreservedComponent) {
  if (true) {
    if (this.a /*516,517*/ /*516,517*/) {
    } else {
    }
  }
}

```

# /out/connected.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function ConnectedComponent_Conditional_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'A');
  }
}
function ConnectedComponent_Conditional_1_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'B');
  }
}
function ConnectedComponent_Conditional_2_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'C');
  }
}
function ConnectedComponent_For_4_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵdomElementStart(0, 'i');
    i0.ɵɵtext(1);
    i0.ɵɵdomElementEnd();
  }
  if (rf & 2) {
    const item_r1: any = ctx.$implicit;
    i0.ɵɵadvance();
    i0.ɵɵtextInterpolate(item_r1);
  }
}
function ConnectedComponent_ForEmpty_5_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'none');
  }
}
function ConnectedComponent_Defer_6_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'D');
  }
}
function ConnectedComponent_DeferLoading_7_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'L');
  }
}
function ConnectedComponent_DeferPlaceholder_8_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'P');
  }
}
function ConnectedPreservedComponent_Conditional_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'A');
  }
}
function ConnectedPreservedComponent_Conditional_1_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, 'B');
  }
}

export class ConnectedComponent {
  a = true;
  b = false;
  items = [1, 2];
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ConnectedComponent, never> =
    function ConnectedComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || ConnectedComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    ConnectedComponent,
    'app-connected',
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
      type: ConnectedComponent,
      selectors: [['app-connected']],
      decls: 11,
      vars: 2,
      template: function ConnectedComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵconditionalCreate(0, ConnectedComponent_Conditional_0_Template, 1, 0)(
            1,
            ConnectedComponent_Conditional_1_Template,
            1,
            0,
          )(2, ConnectedComponent_Conditional_2_Template, 1, 0);
          i0.ɵɵrepeaterCreate(
            3,
            ConnectedComponent_For_4_Template,
            2,
            1,
            'i',
            null,
            i0.ɵɵrepeaterTrackByIdentity,
            false,
            ConnectedComponent_ForEmpty_5_Template,
            1,
            0,
          );
          i0.ɵɵdomTemplate(6, ConnectedComponent_Defer_6_Template, 1, 0)(
            7,
            ConnectedComponent_DeferLoading_7_Template,
            1,
            0,
          )(8, ConnectedComponent_DeferPlaceholder_8_Template, 1, 0);
          i0.ɵɵdefer(9, 6, null, 7, 8);
          i0.ɵɵdeferOnIdle();
        }
        if (rf & 2) {
          i0.ɵɵconditional(ctx.a ? 0 : ctx.b ? 1 : 2);
          i0.ɵɵadvance(3);
          i0.ɵɵrepeater(ctx.items);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ConnectedComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-connected',
                template: `
    @if (a) {A} <!-- c --> @else if (b) {B}
    <!-- between -->
    @else {C}
    @for (item of items; track item) {<i>{{ item }}</i>} <!-- c --> @empty {none}
    @defer (on idle) {D} <!-- c --> @placeholder {P} <!-- c --> @loading {L}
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
    i0.ɵsetClassDebugInfo(ConnectedComponent, {
      className: 'ConnectedComponent',
      filePath: 'connected.component.ts',
      lineNumber: 14,
    });
})();

export class ConnectedPreservedComponent {
  a = true;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ConnectedPreservedComponent, never> =
    function ConnectedPreservedComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || ConnectedPreservedComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    ConnectedPreservedComponent,
    'app-connected-preserved',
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
      type: ConnectedPreservedComponent,
      selectors: [['app-connected-preserved']],
      decls: 4,
      vars: 1,
      template: function ConnectedPreservedComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵconditionalCreate(0, ConnectedPreservedComponent_Conditional_0_Template, 1, 0)(
            1,
            ConnectedPreservedComponent_Conditional_1_Template,
            1,
            0,
          );
          i0.ɵɵdomElementStart(2, 'span');
          i0.ɵɵtext(3, 'after');
          i0.ɵɵdomElementEnd();
        }
        if (rf & 2) {
          i0.ɵɵconditional(ctx.a ? 0 : 1);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ConnectedPreservedComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-connected-preserved',
                template: `@if (a) {A} <!-- c --> @else {B} <span>after</span>`,
                standalone: true,
                preserveWhitespaces: true,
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
    i0.ɵsetClassDebugInfo(ConnectedPreservedComponent, {
      className: 'ConnectedPreservedComponent',
      filePath: 'connected.component.ts',
      lineNumber: 26,
    });
})();

```