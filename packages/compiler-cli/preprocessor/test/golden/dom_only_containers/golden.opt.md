# /out/dom_only.ngtypecheck.ts
```ts
/**
 * TCB for /dom_only.ts
 * @generated
 */

import * as i0 from './dom_only';
import * as i1 from '@angular/animations';
import * as i2 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.DomOnlyCmp) {
  if (true) {
    this.index; /*525,530*/ /*525,530*/
    this.html; /*545,549*/ /*545,549*/
    var _t1 /*481,551*/ = document.createElement('span'); /*481,551*/ /*481,551*/
    _t1.addEventListener(/*488,493*/ 'click', ($event /*T:EP*/): any => {
      this.onClick(/*496,503*/ $event /*504,510*/); /*496,511*/
    }); /*487,512*/
    this.state; /*732,737*/ /*732,737*/
    ($event: i1.AnimationEvent /*T:EP*/): any => {
      this
        .onDone /*753,759*/
        (); /*753,761*/
    };
  }
}

/*tcb2*/
function _tcb2(this: i0.TwoWayCmp) {
  if (true) {
    this.value; /*1142,1147*/ /*1142,1147*/
    var _t1 /*1118,1151*/ = document.createElement('input'); /*1118,1151*/ /*1118,1151*/
    _t1.addEventListener(/*1127,1138*/ 'ngModelLikeChange', ($event /*T:EP*/): any => {
      i2.ɵassertType<typeof _t1>($event.target);
      this.value; /*1142,1147*/ /*1142,1147*/
    }); /*1125,1148*/
  }
}

/*tcb3*/
function _tcb3(this: i0.UnusedImportCmp) {
  if (true) {
    this.label; /*1474,1479*/ /*1474,1479*/
  }
}

/*tcb4*/
function _tcb4(this: i0.UsedImportCmp) {
  if (true) {
    var _t1 /*T:DIR:0*/ /*1703,1736*/ = null! as i0.Highlight; /*T:VAE*/
    _t1.highlight /*1706,1715*/ = 'x'; /*1706,1719*/
    this.label; /*1729,1734*/ /*1729,1734*/
  }
}

/* Diagnostics:
 - (1125, 1148) Can't bind to 'ngModelLike' since it isn't a known property of 'input'.
 - (1413, 1420) All imports are unused
*/

```

# /out/dom_only.ts
```ts
import { Component, Directive, Input } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function DomOnlyCmp_ng_template_5_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵdomElementStart(0, 'b', 3);
    i0.ɵɵtext(1, 'template');
    i0.ɵɵdomElementEnd();
  }
}
function DomOnlyCmp_Defer_8_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵdomElementStart(0, 'i');
    i0.ɵɵtext(1, 'deferred');
    i0.ɵɵdomElementEnd();
  }
}
function DomOnlyCmp_DeferPlaceholder_9_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵdomElementContainerStart(0);
    i0.ɵɵtext(1, 'placeholder');
    i0.ɵɵdomElementContainerEnd();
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
          i0.ɵɵdomElementContainerStart(0);
          i0.ɵɵdomElementStart(1, 'span', 2);
          i0.ɵɵdomListener(
            'click',
            function DomOnlyCmp_Template_span_click_1_listener($event: any): any {
              return ctx.onClick($event);
            },
          );
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementContainerEnd();
          i0.ɵɵdomElementContainer(2)(3, null, 0);
          i0.ɵɵdomTemplate(
            5,
            DomOnlyCmp_ng_template_5_Template,
            2,
            0,
            'ng-template',
            null,
            1,
            i0.ɵɵtemplateRefExtractor,
          );
          i0.ɵɵdomElementStart(7, 'div');
          i0.ɵɵlistener(
            '@fade.done',
            function DomOnlyCmp_Template_div_animation_fade_done_7_listener(): any {
              return ctx.onDone();
            },
          );
          i0.ɵɵdomElementEnd();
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
          i0.ɵɵdomProperty('tabIndex', ctx.index)('innerHTML', ctx.html, i0.ɵɵsanitizeHtml);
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
          i0.ɵɵdomElementStart(0, 'input', 0);
          i0.ɵɵtwoWayListener(
            'ngModelLikeChange',
            function TwoWayCmp_Template_input_ngModelLikeChange_0_listener($event: any): any {
              i0.ɵɵtwoWayBindingSet(ctx.value, $event) || (ctx.value = $event);
              return $event;
            },
          );
          i0.ɵɵdomElementEnd();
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
          i0.ɵɵdomElementContainerStart(0);
          i0.ɵɵdomElementStart(1, 'p', 0);
          i0.ɵɵtext(2, 'unused');
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementContainerEnd();
        }
        if (rf & 2) {
          i0.ɵɵadvance();
          i0.ɵɵdomProperty('title', ctx.label);
        }
      },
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
      dependencies: [Highlight],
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

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/dom_only.ts",
      "category": "error",
      "code": 8002,
      "messageText": "Can't bind to 'ngModelLike' since it isn't a known property of 'input'. Find more at https://next.angular.dev/errors/NG8002",
      "span": {
        "start": 1125,
        "end": 1148
      }
    },
    {
      "filePath": "/dom_only.ts",
      "category": "warning",
      "code": 8113,
      "messageText": "All imports are unused",
      "span": {
        "start": 1413,
        "end": 1420
      }
    }
  ]
}

```