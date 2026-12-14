# /out/external.component.ngtypecheck.ts
```ts
/**
 * TCB for /external.component.ts
 * @generated
 */

import * as i0 from './external.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.TextOnlyCmp) {
  if (true) {
  }
}

/*ngp-tcb-template-sources:{"tcb1":{"className":"TextOnlyCmp","templateFile":"/text-only.component.html","templateUrlExpression":{"start":159,"end":187}}}*/

```

# /out/external.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

// No elements at all: no `ɵɵattachSourceLocations` call.
export class TextOnlyCmp {
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<TextOnlyCmp, never> = function TextOnlyCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || TextOnlyCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    TextOnlyCmp,
    'text-only-cmp',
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
      type: TextOnlyCmp,
      selectors: [['text-only-cmp']],
      decls: 3,
      vars: 0,
      template: function TextOnlyCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵtext(0, 'just text ');
          i0.ɵɵdomElementContainerStart(1);
          i0.ɵɵtext(2, 'and a container');
          i0.ɵɵdomElementContainerEnd();
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        TextOnlyCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'text-only-cmp',
                template: 'just text <ng-container>and a container</ng-container>',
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
    i0.ɵsetClassDebugInfo(TextOnlyCmp, {
      className: 'TextOnlyCmp',
      filePath: 'external.component.ts',
      lineNumber: 8,
    });
})();

```

# /out/locations.component.ngtypecheck.ts
```ts
/**
 * TCB for /locations.component.ts
 * @generated
 */

import * as i0 from './locations.component';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.LocationsCmp) {
  if (true) {
    for (const _t1 /*639,643*/ of this.items /*647,652*/ /*647,652*/! /*647,652*/) {
      '' + _t1 /*681,685*/;
      _t1; /*660,664*/
    }
  }
}

```

# /out/locations.component.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function LocationsCmp_ng_template_5_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵdomElementStart(0, 'em');
    i0.ɵɵtext(1, 'in template');
    i0.ɵɵdomElementEnd();
    i0.ɵɵattachSourceLocations('locations.component.ts', [[0, 527, 11, 22]]);
  }
}
function LocationsCmp_For_14_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵdomElementStart(0, 'li');
    i0.ɵɵtext(1);
    i0.ɵɵdomElementEnd();
    i0.ɵɵattachSourceLocations('locations.component.ts', [[0, 674, 15, 6]]);
  }
  if (rf & 2) {
    const item_r1: any = ctx.$implicit;
    i0.ɵɵadvance();
    i0.ɵɵtextInterpolate(item_r1);
  }
}
function LocationsCmp_ForEmpty_15_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵdomElementStart(0, 'span');
    i0.ɵɵtext(1, 'none');
    i0.ɵɵdomElementEnd();
    i0.ɵɵattachSourceLocations('locations.component.ts', [[0, 715, 17, 6]]);
  }
}

// Only element ops get a location: void elements (`ɵɵelement`) do, `<ng-container>` and
// `<ng-template>` do not, while elements inside a template view are reported by that view.
// Offsets and columns are in UTF-16 code units of this file, so the astral character in the
// comment-like text before `<b>` counts as two.
export class LocationsCmp {
  items = [1, 2];
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<LocationsCmp, never> = function LocationsCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || LocationsCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    LocationsCmp,
    'locations-cmp',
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
      type: LocationsCmp,
      selectors: [['locations-cmp']],
      decls: 16,
      vars: 1,
      consts: [
        ['tpl', ''],
        ['type', 'text'],
        ['r', '1'],
      ],
      template: function LocationsCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElement(0, 'input', 1)(1, 'br');
          i0.ɵɵdomElementContainerStart(2);
          i0.ɵɵdomElementStart(3, 'i');
          i0.ɵɵtext(4, 'in container');
          i0.ɵɵdomElementEnd();
          i0.ɵɵdomElementContainerEnd();
          i0.ɵɵdomTemplate(
            5,
            LocationsCmp_ng_template_5_Template,
            2,
            0,
            'ng-template',
            null,
            0,
            i0.ɵɵtemplateRefExtractor,
          );
          i0.ɵɵdomElementStart(7, 'p');
          i0.ɵɵtext(8, '\uD83D\uDE00 ');
          i0.ɵɵdomElementStart(9, 'b');
          i0.ɵɵtext(10, 'astral');
          i0.ɵɵdomElementEnd()();
          i0.ɵɵnamespaceSVG();
          i0.ɵɵdomElementStart(11, 'svg');
          i0.ɵɵdomElement(12, 'circle', 2);
          i0.ɵɵdomElementEnd();
          i0.ɵɵrepeaterCreate(
            13,
            LocationsCmp_For_14_Template,
            2,
            1,
            'li',
            null,
            i0.ɵɵrepeaterTrackByIdentity,
            false,
            LocationsCmp_ForEmpty_15_Template,
            2,
            0,
            'span',
          );
          i0.ɵɵattachSourceLocations('locations.component.ts', [
            [0, 427, 9, 4],
            [1, 446, 9, 23],
            [3, 470, 10, 18],
            [7, 566, 12, 4],
            [9, 572, 12, 10],
            [11, 594, 13, 4],
            [12, 599, 13, 9],
          ]);
        }
        if (rf & 2) {
          i0.ɵɵadvance(13);
          i0.ɵɵrepeater(ctx.items);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        LocationsCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'locations-cmp',
                template: `
    <input type="text"><br/>
    <ng-container><i>in container</i></ng-container>
    <ng-template #tpl><em>in template</em></ng-template>
    <p>😀 <b>astral</b></p>
    <svg><circle r="1"></circle></svg>
    @for (item of items; track item) {
      <li>{{ item }}</li>
    } @empty {
      <span>none</span>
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
    i0.ɵsetClassDebugInfo(LocationsCmp, {
      className: 'LocationsCmp',
      filePath: 'locations.component.ts',
      lineNumber: 22,
    });
})();

```