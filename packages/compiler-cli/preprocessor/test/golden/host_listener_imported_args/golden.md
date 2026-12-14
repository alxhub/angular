# /out/listener.directive.ts
```ts
import { Directive, HostListener } from '@angular/core';
import { ARGS, KEY_ARG, NOT_AN_ARRAY, NOT_A_STRING, PREFIXED_ARGS } from './constants';
// @ts-ignore
import * as i0 from '@angular/core';

export class ListenerDirective {
  onClick(target: EventTarget) {}

  onKeydown(key: string, event: KeyboardEvent) {}

  onKeyup(length: number) {}

  onFocus() {}

  onBlur() {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ListenerDirective, never> =
    function ListenerDirective_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || ListenerDirective)();
    };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    ListenerDirective,
    '[listener]',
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
      type: ListenerDirective,
      selectors: [['', 'listener', '']],
      hostBindings: function ListenerDirective_HostBindings(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵlistener(
            'click',
            function ListenerDirective_click_HostBindingHandler($event: any): any {
              return ctx.onClick($event.target);
            },
          )('keydown', function ListenerDirective_keydown_HostBindingHandler($event: any): any {
            return ctx.onKeydown($event.key, $event);
          })('keyup', function ListenerDirective_keyup_HostBindingHandler($event: any): any {
            return ctx.onKeyup($event.key.length);
          });
        }
      },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        ListenerDirective,
        [{ type: Directive, args: [{ selector: '[listener]' }] }],
        null,
        {
          onClick: [{ type: HostListener, args: ['click', ARGS] }],
          onKeydown: [{ type: HostListener, args: ['keydown', [KEY_ARG, '$event']] }],
          onKeyup: [{ type: HostListener, args: ['keyup', PREFIXED_ARGS] }],
          onFocus: [{ type: HostListener, args: ['focus', NOT_AN_ARRAY] }],
          onBlur: [{ type: HostListener, args: ['blur', NOT_A_STRING] }],
        },
      );
  }
}

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/listener.directive.ts",
      "category": "error",
      "code": 1010,
      "messageText": "@HostListener's second argument must be a string array",
      "span": {
        "start": 478,
        "end": 490
      }
    },
    {
      "filePath": "/listener.directive.ts",
      "category": "error",
      "code": 1010,
      "messageText": "Failed to resolve @HostListener.args at position 0 to a string",
      "span": {
        "start": 532,
        "end": 544
      }
    }
  ]
}

```