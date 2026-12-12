# /out/host.ngtypecheck.ts
```ts
/**
 * TCB for /host.ts
 * @generated
 */

import * as i0 from './host';
import * as i1 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.LegacyHostDirective) {
  if (true) {
  }
  if (true /*hostBindingsBlockGuard*/) {
    this.user /*277,281*/ /*277,281*/?.profile /*283,290*/ /*277,290*/
      ?.name /*292,296*/ /*277,296*/;
    this
      .lookup /*322,328*/
      () /*322,330*/?.id /*332,334*/ /*322,334*/;
    this.list /*363,367*/ /*363,367*/?.length /*369,375*/ /*363,375*/ > 0 /*378,379*/ /*363,379*/;
    var _t1 = document.createElement('ng-directive'); /*436,455*/
    _t1.addEventListener(/*387,394*/ 'click', ($event /*T:EP*/): any => {
      this.user /*398,402*/ /*398,402*/
        ?.select /*404,410*/ /*398,410*/
        ?.() /*398,412*/;
    }) /*387,412*/;
  }
}

```

# /out/host.ts
```ts
import { Directive } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

// With legacy optional chaining, host safe reads are expanded into temporaries by the
// pipeline's safe-read and temporary-variable phases, like template bindings.
export class LegacyHostDirective {
  user: { profile: { name: string } | null; select(): void } | null = null;
  list: string[] | null = null;
  lookup(): { id: string } | null {
    return null;
  }
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<LegacyHostDirective, never> =
    function LegacyHostDirective_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || LegacyHostDirective)();
    };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    LegacyHostDirective,
    '[legacyHost]',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /*@__PURE__*/ i0.ɵɵdefineDirective({
      type: LegacyHostDirective,
      selectors: [['', 'legacyHost', '']],
      hostVars: 4,
      hostBindings: function LegacyHostDirective_HostBindings(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵlistener('click', function LegacyHostDirective_click_HostBindingHandler(): any {
            return ctx.user == null ? null : ctx.user.select();
          });
        }
        if (rf & 2) {
          let tmp_1_0;
          i0.ɵɵdomProperty(
            'title',
            ctx.user == null ? null : ctx.user.profile == null ? null : ctx.user.profile.name,
          );
          i0.ɵɵattribute('data-id', (tmp_1_0 = ctx.lookup()) == null ? null : tmp_1_0.id);
          i0.ɵɵclassProp('has-items', (ctx.list == null ? null : ctx.list.length) > 0);
        }
      },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        LegacyHostDirective,
        [
          {
            type: Directive,
            args: [
              {
                selector: '[legacyHost]',
                host: {
                  '[title]': 'user?.profile?.name',
                  '[attr.data-id]': 'lookup()?.id',
                  '[class.has-items]': 'list?.length > 0',
                  '(click)': 'user?.select()',
                },
              },
            ],
          },
        ],
        null,
        null,
      );
  }
}

```