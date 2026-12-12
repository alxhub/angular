# /out/dom_only.ts
```ts
import { Component, Directive, Input } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function DomOnlyCmp_ng_template_5_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelementStart(0, 'b', 3);
    i0.ɵɵtext(1, 'template');
    i0.ɵɵelementEnd();
  }
}
function DomOnlyCmp_Defer_8_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelementStart(0, 'i');
    i0.ɵɵtext(1, 'deferred');
    i0.ɵɵelementEnd();
  }
}
function DomOnlyCmp_DeferPlaceholder_9_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelementContainerStart(0);
    i0.ɵɵtext(1, 'placeholder');
    i0.ɵɵelementContainerEnd();
  }
}

export class Highlight {
  highlight = '';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<Highlight, never> = function Highlight_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || Highlight)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    Highlight,
    '[highlight]',
    never,
    { 'highlight': { 'alias': 'highlight'; 'required': false } },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: Highlight,
      selectors: [['', 'highlight', '']],
      inputs: { highlight: 'highlight' },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        Highlight,
        [{ type: Directive, args: [{ selector: '[highlight]' }] }],
        null,
        { highlight: [{ type: Input }] },
      );
  }
}

// Standalone and no directive matches anywhere in the template: DOM-only instructions for
// elements, containers (`ɵɵdomElementContainer*`), templates, listeners and properties.
// Legacy animation bindings and listeners keep the full instructions.
export class DomOnlyCmp {
  index = 1;
  html = '';
  label = '';
  state = 'in';
  onClick(e: Event) {}
  onDone() {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<DomOnlyCmp, never> = function DomOnlyCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || DomOnlyCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    DomOnlyCmp,
    'dom-only-cmp',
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
      type: DomOnlyCmp,
      selectors: [['dom-only-cmp']],
      decls: 12,
      vars: 3,
      consts: [
        ['ref', ''],
        ['tpl', ''],
        [3, 'click', 'tabindex', 'innerHtml'],
        ['title', 'static'],
      ],
      template: function DomOnlyCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementContainerStart(0);
          i0.ɵɵelementStart(1, 'span', 2);
          i0.ɵɵlistener(
            'click',
            function DomOnlyCmp_Template_span_click_1_listener($event: any): any {
              return ctx.onClick($event);
            },
          );
          i0.ɵɵelementEnd();
          i0.ɵɵelementContainerEnd();
          i0.ɵɵelementContainer(2)(3, null, 0);
          i0.ɵɵtemplate(
            5,
            DomOnlyCmp_ng_template_5_Template,
            2,
            0,
            'ng-template',
            null,
            1,
            i0.ɵɵtemplateRefExtractor,
          );
          i0.ɵɵelementStart(7, 'div');
          i0.ɵɵlistener(
            '@fade.done',
            function DomOnlyCmp_Template_div_animation_fade_done_7_listener(): any {
              return ctx.onDone();
            },
          );
          i0.ɵɵelementEnd();
          i0.ɵɵdomTemplate(8, DomOnlyCmp_Defer_8_Template, 2, 0)(
            9,
            DomOnlyCmp_DeferPlaceholder_9_Template,
            2,
            0,
          );
          i0.ɵɵdefer(10, 8, null, null, 9);
          i0.ɵɵdeferOnIdle();
        }
        if (rf & 2) {
          i0.ɵɵadvance();
          i0.ɵɵproperty('tabindex', ctx.index)('innerHtml', ctx.html, i0.ɵɵsanitizeHtml);
          i0.ɵɵadvance(6);
          i0.ɵɵproperty('@fade', ctx.state);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        DomOnlyCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'dom-only-cmp',
                template: `
    <ng-container><span (click)="onClick($event)" [tabindex]="index" [innerHtml]="html"></span></ng-container>
    <ng-container></ng-container>
    <ng-container #ref></ng-container>
    <ng-template #tpl><b title="static">template</b></ng-template>
    <div [@fade]="state" (@fade.done)="onDone()"></div>
    @defer (on idle) {
      <i>deferred</i>
    } @placeholder {
      <ng-container>placeholder</ng-container>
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
    i0.ɵsetClassDebugInfo(DomOnlyCmp, {
      className: 'DomOnlyCmp',
      filePath: 'dom_only.ts',
      lineNumber: 26,
    });
})();

// Two-way bindings have no DOM-only variant.
export class TwoWayCmp {
  value = '';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<TwoWayCmp, never> = function TwoWayCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || TwoWayCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    TwoWayCmp,
    'two-way-cmp',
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
      type: TwoWayCmp,
      selectors: [['two-way-cmp']],
      decls: 1,
      vars: 1,
      consts: [[3, 'ngModelLikeChange', 'ngModelLike']],
      template: function TwoWayCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementStart(0, 'input', 0);
          i0.ɵɵtwoWayListener(
            'ngModelLikeChange',
            function TwoWayCmp_Template_input_ngModelLikeChange_0_listener($event: any): any {
              i0.ɵɵtwoWayBindingSet(ctx.value, $event) || (ctx.value = $event);
              return $event;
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
        TwoWayCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'two-way-cmp',
                template: `<input [(ngModelLike)]="value" />`,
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
    i0.ɵsetClassDebugInfo(TwoWayCmp, {
      className: 'TwoWayCmp',
      filePath: 'dom_only.ts',
      lineNumber: 40,
    });
})();

// Importing a directive that matches nothing in the template still compiles DOM-only:
// only directives the template actually uses count as directive dependencies.
export class UnusedImportCmp {
  label = '';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<UnusedImportCmp, never> = function UnusedImportCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || UnusedImportCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    UnusedImportCmp,
    'unused-import-cmp',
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
      type: UnusedImportCmp,
      selectors: [['unused-import-cmp']],
      decls: 3,
      vars: 1,
      consts: [[3, 'title']],
      template: function UnusedImportCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementContainerStart(0);
          i0.ɵɵelementStart(1, 'p', 0);
          i0.ɵɵtext(2, 'unused');
          i0.ɵɵelementEnd();
          i0.ɵɵelementContainerEnd();
        }
        if (rf & 2) {
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.label);
        }
      },
      dependencies: i0.ɵɵgetComponentDepsFactory(UnusedImportCmp, [Highlight]),
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        UnusedImportCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'unused-import-cmp',
                imports: [Highlight],
                template: `<ng-container><p [title]="label">unused</p></ng-container>`,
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
    i0.ɵsetClassDebugInfo(UnusedImportCmp, {
      className: 'UnusedImportCmp',
      filePath: 'dom_only.ts',
      lineNumber: 51,
    });
})();

// A matching directive disables DOM-only mode.
export class UsedImportCmp {
  label = '';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<UsedImportCmp, never> = function UsedImportCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || UsedImportCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    UsedImportCmp,
    'used-import-cmp',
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
      type: UsedImportCmp,
      selectors: [['used-import-cmp']],
      decls: 3,
      vars: 1,
      consts: [['highlight', 'x', 3, 'title']],
      template: function UsedImportCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementContainerStart(0);
          i0.ɵɵelementStart(1, 'p', 0);
          i0.ɵɵtext(2, 'used');
          i0.ɵɵelementEnd();
          i0.ɵɵelementContainerEnd();
        }
        if (rf & 2) {
          i0.ɵɵadvance();
          i0.ɵɵproperty('title', ctx.label);
        }
      },
      dependencies: i0.ɵɵgetComponentDepsFactory(UsedImportCmp, [Highlight]),
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        UsedImportCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'used-import-cmp',
                imports: [Highlight],
                template: `<ng-container><p highlight="x" [title]="label">used</p></ng-container>`,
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
    i0.ɵsetClassDebugInfo(UsedImportCmp, {
      className: 'UsedImportCmp',
      filePath: 'dom_only.ts',
      lineNumber: 61,
    });
})();

```