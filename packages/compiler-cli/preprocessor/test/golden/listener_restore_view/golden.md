# /out/restore.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function EmbeddedCmp_Conditional_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    const _r1: any = i0.ɵɵgetCurrentView();
    i0.ɵɵelementStart(0, 'button', 0);
    i0.ɵɵlistener(
      'click',
      function EmbeddedCmp_Conditional_0_Template_button_click_0_listener($event: any): any {
        return $event.preventDefault();
      },
    )(
      'dblclick',
      function EmbeddedCmp_Conditional_0_Template_button_dblclick_0_listener($event: any): any {
        i0.ɵɵrestoreView(_r1);
        $event.preventDefault();
        return i0.ɵɵresetView($event.stopPropagation());
      },
    );
    i0.ɵɵelementEnd();
  }
}

// Listeners restore their view (`ɵɵrestoreView`) when the view may need it: always in embedded
// views, and in the root view when it declares a local reference or `@let`. A handler that turns
// out to be just `restoreView(); return resetView(expr)` is reduced to `return expr`.
export class RootRefCmp {
  value = '';
  onClick() {}
  first(e: Event) {}
  second() {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<RootRefCmp, never> = function RootRefCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || RootRefCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    RootRefCmp,
    'root-ref-cmp',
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
      type: RootRefCmp,
      selectors: [['root-ref-cmp']],
      decls: 2,
      vars: 1,
      consts: [
        ['field', ''],
        [3, 'click', 'ngModelLikeChange', 'keyup', 'ngModelLike'],
      ],
      template: function RootRefCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          const _r1: any = i0.ɵɵgetCurrentView();
          i0.ɵɵelementStart(0, 'input', 1, 0);
          i0.ɵɵlistener('click', function RootRefCmp_Template_input_click_0_listener(): any {
            return ctx.onClick();
          });
          i0.ɵɵtwoWayListener(
            'ngModelLikeChange',
            function RootRefCmp_Template_input_ngModelLikeChange_0_listener($event: any): any {
              i0.ɵɵrestoreView(_r1);
              i0.ɵɵtwoWayBindingSet(ctx.value, $event) || (ctx.value = $event);
              return i0.ɵɵresetView($event);
            },
          );
          i0.ɵɵlistener(
            'keyup',
            function RootRefCmp_Template_input_keyup_0_listener($event: any): any {
              i0.ɵɵrestoreView(_r1);
              ctx.first($event);
              return i0.ɵɵresetView(ctx.second());
            },
          );
          i0.ɵɵelementEnd();
        }
        if (rf & 2) {
          i0.ɵɵtwoWayProperty('ngModelLike', ctx.value);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        RootRefCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'root-ref-cmp',
                template: `
    <input #field (click)="onClick()" [(ngModelLike)]="value" (keyup)="first($event); second()" />
  `,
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
    i0.ɵsetClassDebugInfo(RootRefCmp, {
      className: 'RootRefCmp',
      filePath: 'restore.ts',
      lineNumber: 12,
    });
})();

export class RootLetCmp {
  onClick() {}
  first(e: Event) {}
  second() {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<RootLetCmp, never> = function RootLetCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || RootLetCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    RootLetCmp,
    'root-let-cmp',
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
      type: RootLetCmp,
      selectors: [['root-let-cmp']],
      decls: 2,
      vars: 1,
      consts: [[3, 'click', 'dblclick']],
      template: function RootLetCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          const _r1: any = i0.ɵɵgetCurrentView();
          i0.ɵɵelementStart(0, 'button', 0);
          i0.ɵɵlistener('click', function RootLetCmp_Template_button_click_0_listener(): any {
            return ctx.onClick();
          })('dblclick', function RootLetCmp_Template_button_dblclick_0_listener($event: any): any {
            i0.ɵɵrestoreView(_r1);
            ctx.first($event);
            return i0.ɵɵresetView(ctx.second());
          });
          i0.ɵɵtext(1);
          i0.ɵɵelementEnd();
        }
        if (rf & 2) {
          const total_r2: any = 1 + 2;
          i0.ɵɵadvance();
          i0.ɵɵtextInterpolate(total_r2);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        RootLetCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'root-let-cmp',
                template: `
    @let total = 1 + 2;
    <button (click)="onClick()" (dblclick)="first($event); second()">{{ total }}</button>
  `,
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
    i0.ɵsetClassDebugInfo(RootLetCmp, {
      className: 'RootLetCmp',
      filePath: 'restore.ts',
      lineNumber: 26,
    });
})();

export class NoScopeCmp {
  first(e: Event) {}
  second() {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<NoScopeCmp, never> = function NoScopeCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || NoScopeCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    NoScopeCmp,
    'no-scope-cmp',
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
      type: NoScopeCmp,
      selectors: [['no-scope-cmp']],
      decls: 1,
      vars: 0,
      consts: [[3, 'click']],
      template: function NoScopeCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementStart(0, 'button', 0);
          i0.ɵɵlistener(
            'click',
            function NoScopeCmp_Template_button_click_0_listener($event: any): any {
              ctx.first($event);
              return ctx.second();
            },
          );
          i0.ɵɵelementEnd();
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        NoScopeCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'no-scope-cmp',
                template: `<button (click)="first($event); second()"></button>`,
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
    i0.ɵsetClassDebugInfo(NoScopeCmp, {
      className: 'NoScopeCmp',
      filePath: 'restore.ts',
      lineNumber: 36,
    });
})();

export class EmbeddedCmp {
  show = true;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<EmbeddedCmp, never> = function EmbeddedCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || EmbeddedCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    EmbeddedCmp,
    'embedded-cmp',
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
      type: EmbeddedCmp,
      selectors: [['embedded-cmp']],
      decls: 1,
      vars: 1,
      consts: [[3, 'click', 'dblclick']],
      template: function EmbeddedCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵconditionalCreate(0, EmbeddedCmp_Conditional_0_Template, 1, 0, 'button');
        }
        if (rf & 2) {
          i0.ɵɵconditional(ctx.show ? 0 : -1);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        EmbeddedCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'embedded-cmp',
                template: `
    @if (show) {
      <button (click)="$event.preventDefault()" (dblclick)="$event.preventDefault(); $event.stopPropagation()"></button>
    }
  `,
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
    i0.ɵsetClassDebugInfo(EmbeddedCmp, {
      className: 'EmbeddedCmp',
      filePath: 'restore.ts',
      lineNumber: 49,
    });
})();

```