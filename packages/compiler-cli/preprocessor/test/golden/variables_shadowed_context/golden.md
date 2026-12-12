# /out/shadow.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function ShadowTemplateCmp_ng_template_0_ng_template_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0);
  }
  if (rf & 2) {
    const a_r1: any = ctx.b;
    i0.ɵɵtextInterpolate(a_r1);
  }
}
function ShadowTemplateCmp_ng_template_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtemplate(0, ShadowTemplateCmp_ng_template_0_ng_template_0_Template, 1, 1, 'ng-template');
  }
}
function ShadowForCmp_For_1_For_1_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0);
  }
  if (rf & 2) {
    const item_r1: any = ctx.$implicit;
    i0.ɵɵtextInterpolate1(' ', item_r1, ' ');
  }
}
function ShadowForCmp_For_1_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵrepeaterCreate(
      0,
      ShadowForCmp_For_1_For_1_Template,
      1,
      1,
      null,
      null,
      i0.ɵɵrepeaterTrackByIdentity,
    );
  }
  if (rf & 2) {
    const item_r2: any = ctx.$implicit;
    i0.ɵɵrepeater(item_r2.children);
  }
}
function ShadowLetCmp_ng_template_0_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0);
  }
  if (rf & 2) {
    const x_r1: any = ctx.$implicit;
    i0.ɵɵtextInterpolate(x_r1);
  }
}

// A template variable that shadows a same-named variable from a parent view must get its own
// semantic variable (upstream generate_variables/resolve_names), never a duplicate const.
export class ShadowTemplateCmp {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ShadowTemplateCmp, never> =
    function ShadowTemplateCmp_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || ShadowTemplateCmp)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    ShadowTemplateCmp,
    'shadow-template-cmp',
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
      type: ShadowTemplateCmp,
      selectors: [['shadow-template-cmp']],
      decls: 1,
      vars: 0,
      template: function ShadowTemplateCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵtemplate(0, ShadowTemplateCmp_ng_template_0_Template, 1, 0, 'ng-template');
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ShadowTemplateCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'shadow-template-cmp',
                template: `<ng-template let-a><ng-template let-a="b">{{ a }}</ng-template></ng-template>`,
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
    i0.ɵsetClassDebugInfo(ShadowTemplateCmp, {
      className: 'ShadowTemplateCmp',
      filePath: 'shadow.ts',
      lineNumber: 9,
    });
})();

export class ShadowForCmp {
  items: any[] = [];
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ShadowForCmp, never> = function ShadowForCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || ShadowForCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    ShadowForCmp,
    'shadow-for-cmp',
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
      type: ShadowForCmp,
      selectors: [['shadow-for-cmp']],
      decls: 2,
      vars: 0,
      template: function ShadowForCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵrepeaterCreate(
            0,
            ShadowForCmp_For_1_Template,
            2,
            0,
            null,
            null,
            i0.ɵɵrepeaterTrackByIdentity,
          );
        }
        if (rf & 2) {
          i0.ɵɵrepeater(ctx.items);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ShadowForCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'shadow-for-cmp',
                template: `
    @for (item of items; track item) {
      @for (item of item.children; track item) {
        {{ item }}
      }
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
    i0.ɵsetClassDebugInfo(ShadowForCmp, {
      className: 'ShadowForCmp',
      filePath: 'shadow.ts',
      lineNumber: 21,
    });
})();

export class ShadowLetCmp {
  value = 1;
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ShadowLetCmp, never> = function ShadowLetCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || ShadowLetCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    ShadowLetCmp,
    'shadow-let-cmp',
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
      type: ShadowLetCmp,
      selectors: [['shadow-let-cmp']],
      decls: 2,
      vars: 1,
      template: function ShadowLetCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵtemplate(0, ShadowLetCmp_ng_template_0_Template, 1, 1, 'ng-template');
          i0.ɵɵtext(1);
        }
        if (rf & 2) {
          const x_r2: any = ctx.value;
          i0.ɵɵadvance();
          i0.ɵɵtextInterpolate1(' ', x_r2, ' ');
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ShadowLetCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'shadow-let-cmp',
                template: `
    @let x = value;
    <ng-template let-x>{{ x }}</ng-template>
    {{ x }}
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
    i0.ɵsetClassDebugInfo(ShadowLetCmp, {
      className: 'ShadowLetCmp',
      filePath: 'shadow.ts',
      lineNumber: 33,
    });
})();

```