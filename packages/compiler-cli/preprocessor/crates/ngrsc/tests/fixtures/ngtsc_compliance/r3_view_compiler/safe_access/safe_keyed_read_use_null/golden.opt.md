# /out/safe_keyed_read_use_null.ngtypecheck.ts
```ts
/**
 * TCB for /safe_keyed_read_use_null.ts
 * @generated
 */

import * as i0 from './safe_keyed_read_use_null';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.MyApp) {
  if (true) {
    'Your last name is ' /*100,120*/ +
      (this.unknownNames /*124,136*/ /*124,136*/?.[0 /*139,140*/] /*124,141*/ ||
        'unknown' /*145,154*/) /*124,154*/ /*100,155*/;
    '' +
      this
        .knownNames /*174,184*/ /*174,184*/?.[0 /*187,188*/] /*174,189*/?.[1 /*192,193*/] /*174,194*/ +
      (this
        .species /*226,233*/ /*226,233*/?.[0 /*236,237*/] /*226,238*/?.[1 /*241,242*/] /*226,243*/?.[2 /*246,247*/] /*226,248*/?.[3 /*251,252*/] /*226,253*/?.[4 /*256,257*/] /*226,258*/?.[5 /*261,262*/] /*226,263*/ ||
        'unknown' /*267,276*/) /*226,276*/ +
      this.speciesMap /*305,315*/ /*305,315*/?.[
        this.keys /*318,322*/ /*318,322*/?.[0 /*325,326*/] /*318,327*/ ??
          'key' /*331,336*/ /*318,336*/
      ] /*305,337*/ +
      this.speciesMap /*366,376*/ /*366,376*/?.['key' /*379,384*/] /*366,385*/;
  }
}

```

# /out/safe_keyed_read_use_null.ts
```ts
import { Component, NgModule } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

export class MyApp {
  unknownNames: string[] | null = null;
  knownNames: string[][] = [['Frodo', 'Bilbo']];
  species = null;
  keys = null;
  speciesMap: Record<string, string> = { key: 'unknown' };
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<MyApp, never> = function MyApp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || MyApp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    MyApp,
    'ng-component',
    never,
    {},
    {},
    never,
    never,
    false,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineComponent({
      type: MyApp,
      selectors: [['ng-component']],
      standalone: false,
      decls: 2,
      vars: 5,
      consts: [[3, 'title']],
      template: function MyApp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementStart(0, 'span', 0);
          i0.ɵɵtext(1);
          i0.ɵɵelementEnd();
        }
        if (rf & 2) {
          i0.ɵɵproperty(
            'title',
            'Your last name is ' +
              ((ctx.unknownNames == null ? null : ctx.unknownNames[0]) || 'unknown'),
          );
          i0.ɵɵadvance();
          i0.ɵɵtextInterpolate4(
            ' Hello, ',
            ctx.knownNames == null ? null : ctx.knownNames[0] == null ? null : ctx.knownNames[0][1],
            '! You are a Balrog: ',
            (ctx.species == null
              ? null
              : ctx.species[0] == null
                ? null
                : ctx.species[0][1] == null
                  ? null
                  : ctx.species[0][1][2] == null
                    ? null
                    : ctx.species[0][1][2][3] == null
                      ? null
                      : ctx.species[0][1][2][3][4] == null
                        ? null
                        : ctx.species[0][1][2][3][4][5]) || 'unknown',
            ' You are an Elf: ',
            ctx.speciesMap == null
              ? null
              : ctx.speciesMap[(ctx.keys == null ? null : ctx.keys[0]) ?? 'key'],
            ' You are an Orc: ',
            ctx.speciesMap == null ? null : ctx.speciesMap['key'],
            ' ',
          );
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        MyApp,
        [
          {
            type: Component,
            args: [
              {
                template: `
    <span [title]="'Your last name is ' + (unknownNames?.[0] || 'unknown')">
      Hello, {{ knownNames?.[0]?.[1] }}!
      You are a Balrog: {{ species?.[0]?.[1]?.[2]?.[3]?.[4]?.[5] || 'unknown' }}
      You are an Elf: {{ speciesMap?.[keys?.[0] ?? 'key'] }}
      You are an Orc: {{ speciesMap?.['key'] }}
    </span>
`,
                standalone: false,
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
    i0.ɵsetClassDebugInfo(MyApp, {
      className: 'MyApp',
      filePath: 'safe_keyed_read_use_null.ts',
      lineNumber: 14,
    });
})();

export class MyModule {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<MyModule, never> = function MyModule_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || MyModule)();
  };
  // @ts-ignore
  static ɵmod: i0.ɵɵNgModuleDeclaration<MyModule, [typeof MyApp], never, never> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineNgModule({ type: MyModule });
  // @ts-ignore
  static ɵinj: i0.ɵɵInjectorDeclaration<MyModule> =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineInjector({});
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        MyModule,
        [{ type: NgModule, args: [{ declarations: [MyApp] }] }],
        null,
        null,
      );
  }
}
(function (): any {
  (typeof ngJitMode === 'undefined' || ngJitMode) &&
    i0.ɵɵsetNgModuleScope(MyModule, { declarations: [MyApp] });
})();

```