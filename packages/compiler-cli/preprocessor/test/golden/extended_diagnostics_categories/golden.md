# /out/app.component.ts
```ts
// Ünïcödé before the component: its file's offsets differ from the template's.
import { Component, Directive, signal } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function AppComponent_For_5_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    const _r1: any = i0.ɵɵgetCurrentView();
    i0.ɵɵelementStart(0, 'button', 2);
    i0.ɵɵlistener('click', function AppComponent_For_5_Template_button_click_0_listener(): any {
      const $index_r2: any = i0.ɵɵrestoreView(_r1).$index;
      // @ts-ignore
      return i0.ɵɵresetView(($index_r2 = 1));
    });
    i0.ɵɵtext(1);
    i0.ɵɵelementEnd();
  }
  if (rf & 2) {
    const item_r3: any = ctx.$implicit;
    i0.ɵɵadvance();
    i0.ɵɵtextInterpolate(item_r3);
  }
}
function InlineComponent_Defer_1_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0, ' deferred ');
  }
}

export class UsedDir {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<UsedDir, never> = function UsedDir_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || UsedDir)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    UsedDir,
    '[usedDir]',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({ type: UsedDir, selectors: [['', 'usedDir', '']] });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        UsedDir,
        [{ type: Directive, args: [{ selector: '[usedDir]' }] }],
        null,
        null,
      );
  }
}

export class UnusedDir {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<UnusedDir, never> = function UnusedDir_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || UnusedDir)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    UnusedDir,
    '[unusedDir]',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({ type: UnusedDir, selectors: [['', 'unusedDir', '']] });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        UnusedDir,
        [{ type: Directive, args: [{ selector: '[unusedDir]' }] }],
        null,
        null,
      );
  }
}

export class AppComponent {
  name = '';
  count = signal(
    0,
    ...((ngDevMode ? [{ debugName: 'count' }] : /* istanbul ignore next */ []) as []),
  );
  items: string[] = [];
  a: string | null = null;
  b = '';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<AppComponent, never> = function AppComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || AppComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    AppComponent,
    'app-root',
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
      type: AppComponent,
      selectors: [['app-root']],
      decls: 7,
      vars: 2,
      consts: [
        ['usedDir', '', 3, '[value]'],
        ['ngSkipHydration', 'false'],
        [3, 'click'],
      ],
      template: function AppComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementStart(0, 'p');
          i0.ɵɵtext(1, 'Gr\u00FC\u00DFe \uD83D\uDE0A');
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(2, 'input', 0);
          i0.ɵɵlistener('[value]', function AppComponent_Template_input__value__2_listener(): any {
            return ctx.name;
          });
          i0.ɵɵelementEnd();
          i0.ɵɵtext(3);
          i0.ɵɵrepeaterCreate(
            4,
            AppComponent_For_5_Template,
            2,
            1,
            'button',
            null,
            i0.ɵɵrepeaterTrackByIdentity,
          );
          i0.ɵɵelement(6, 'div', 1);
        }
        if (rf & 2) {
          1;
          i0.ɵɵadvance(3);
          i0.ɵɵtextInterpolate2('\n', ctx.count, ' ', (ctx.a ?? ctx.b) || ctx.name, '\n');
          i0.ɵɵadvance();
          i0.ɵɵrepeater(ctx.items);
        }
      },
      dependencies: i0.ɵɵgetComponentDepsFactory(AppComponent, [UsedDir, UnusedDir]),
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        AppComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-root',
                imports: [UsedDir, UnusedDir],
                template:
                  '<p>Gr\u00FC\u00DFe \uD83D\uDE0A</p>\n<input ([value])="name" usedDir>\n@let unused = 1;\n{{ count }} {{ a ?? b || name }}\n@for (item of items; track item) {\n  <button (click)="$index = 1">{{ item }}</button>\n}\n<div ngSkipHydration="false"></div>',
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
    i0.ɵsetClassDebugInfo(AppComponent, {
      className: 'AppComponent',
      filePath: 'app.component.ts',
      lineNumber: 15,
    });
})();

export class InlineComponent {
  go() {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<InlineComponent, never> = function InlineComponent_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || InlineComponent)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    InlineComponent,
    'app-inline',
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
      type: InlineComponent,
      selectors: [['app-inline']],
      decls: 6,
      vars: 3,
      consts: [
        ['usedDir', '', 'class.active', 'true'],
        [3, 'click'],
      ],
      template: function InlineComponent_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelement(0, 'div', 0);
          i0.ɵɵdomTemplate(1, InlineComponent_Defer_1_Template, 1, 0);
          i0.ɵɵdefer(2, 1);
          i0.ɵɵdeferOnImmediate();
          i0.ɵɵdeferPrefetchOnIdle();
          i0.ɵɵelementStart(4, 'button', 1);
          i0.ɵɵlistener('click', function InlineComponent_Template_button_click_4_listener(): any {
            return (): any => ctx.go();
          });
          i0.ɵɵtext(5, 'go');
          i0.ɵɵelementEnd();
        }
        if (rf & 2) {
          i0.ɵɵstyleProp('width', 100);
          i0.ɵɵattribute('width.px', 1);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        InlineComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'app-inline',
                template: `
    <div usedDir [style.width]="100" [attr.width.px]="1" class.active="true"></div>
    @defer (on immediate; prefetch on idle) { deferred }
    <button (click)="() => go()">go</button>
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
    i0.ɵsetClassDebugInfo(InlineComponent, {
      className: 'InlineComponent',
      filePath: 'app.component.ts',
      lineNumber: 31,
    });
})();

```