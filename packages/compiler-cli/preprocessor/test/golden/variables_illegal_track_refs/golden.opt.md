# /out/track_illegal.ngtypecheck.ts
```ts
/**
 * TCB for /track_illegal.ts
 * @generated
 */

import * as i0 from './track_illegal';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.TrackIllegalCmp) {
  if (true) {
    const _t1 /*298,304*/ = 1 /*307,308*/; /*293,309*/
    var _t4 /*274,288*/ = document.createElement('input'); /*274,288*/ /*274,288*/
    var _t3 /*282,285*/ = _t4; /*281,285*/
    for (const _t2 /*320,324*/ of this.items /*328,333*/ /*328,333*/! /*328,333*/) {
      '' + _t2 /*372,376*/;
      _t3 /*341,344*/.value /*345,350*/ /*341,350*/ + _t1 /*353,359*/; /*341,359*/
    }
  }
}

/* Diagnostics:
 - (341, 344) Cannot access 'ref' inside of a track expression. Only 'item', '$index' and properties on the containing component are available to this expression.
 - (353, 359) Cannot access 'letVar' inside of a track expression. Only 'item', '$index' and properties on the containing component are available to this expression.
 - (293, 309) @let letVar is declared but its value is never read. Find more at https://angular.dev/extended-diagnostics/NG8112
*/

```

# /out/track_illegal.ts
```ts
import { Component } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

function _forTrack0($index: number, $item: any): any {
  /* @ts-ignore */
  return i0.ɵɵinvalid().value + this.letVar;
}
function TrackIllegalCmp_For_3_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵtext(0);
  }
  if (rf & 2) {
    const item_r1: any = ctx.$implicit;
    i0.ɵɵtextInterpolate1(' ', item_r1, ' ');
  }
}

// Local references and `@let` declarations cannot be read from a track function
// (upstream remove_illegal_track_references.ts / remove_illegal_let_references.ts).
export class TrackIllegalCmp {
  items: any[] = [];
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<TrackIllegalCmp, never> = function TrackIllegalCmp_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || TrackIllegalCmp)();
  };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    TrackIllegalCmp,
    'track-illegal-cmp',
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
      type: TrackIllegalCmp,
      selectors: [['track-illegal-cmp']],
      decls: 4,
      vars: 0,
      consts: [['ref', '']],
      template: function TrackIllegalCmp_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵdomElement(0, 'input', null, 0);
          i0.ɵɵrepeaterCreate(
            2,
            TrackIllegalCmp_For_3_Template,
            1,
            1,
            null,
            null,
            _forTrack0,
            true,
          );
        }
        if (rf & 2) {
          1;
          i0.ɵɵadvance(2);
          i0.ɵɵrepeater(ctx.items);
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        TrackIllegalCmp,
        [
          {
            type: Component,
            args: [
              {
                selector: 'track-illegal-cmp',
                template: `
    <input #ref />
    @let letVar = 1;
    @for (item of items; track ref.value + letVar) {
      {{ item }}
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
    i0.ɵsetClassDebugInfo(TrackIllegalCmp, {
      className: 'TrackIllegalCmp',
      filePath: 'track_illegal.ts',
      lineNumber: 15,
    });
})();

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/track_illegal.ts",
      "category": "warning",
      "code": 8112,
      "messageText": "@let letVar is declared but its value is never read. Find more at https://angular.dev/extended-diagnostics/NG8112",
      "span": {
        "start": 293,
        "end": 309
      }
    },
    {
      "filePath": "/track_illegal.ts",
      "category": "error",
      "code": 8009,
      "messageText": "Cannot access 'ref' inside of a track expression. Only 'item', '$index' and properties on the containing component are available to this expression.",
      "span": {
        "start": 341,
        "end": 344
      }
    },
    {
      "filePath": "/track_illegal.ts",
      "category": "error",
      "code": 8009,
      "messageText": "Cannot access 'letVar' inside of a track expression. Only 'item', '$index' and properties on the containing component are available to this expression.",
      "span": {
        "start": 353,
        "end": 359
      }
    }
  ]
}

```