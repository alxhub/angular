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
          i0.ɵɵelement(0, 'input', null, 0);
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