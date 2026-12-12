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