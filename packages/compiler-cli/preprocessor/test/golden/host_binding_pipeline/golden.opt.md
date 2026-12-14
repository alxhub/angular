# /out/host.ngtypecheck.ts
```ts
/**
 * TCB for /host.ts
 * @generated
 */

import * as i0 from './host';
import * as i1 from '@angular/animations';
import * as i2 from '@angular/core';

/*tcb1*/
function _tcb1(this: i0.HostJobDirective) {
  if (true) {
  }
  if (true /*hostBindingsBlockGuard*/) {
    this.user /*405,409*/ /*405,409*/?.name; /*411,415*/ /*405,415*/
    [this.first /*445,450*/ /*445,450*/, this.second /*452,458*/ /*452,458*/]; /*444,459*/
    this.label; /*488,493*/ /*488,493*/
    this.describedBy; /*523,534*/ /*523,534*/
    ({ 'width' /*554,559*/: this.width /*561,566*/ /*561,566*/ }); /*553,567*/
    this.classes; /*586,593*/ /*586,593*/
    this.height; /*622,628*/ /*622,628*/
    this.isActive; /*654,662*/ /*654,662*/
    this.index; /*684,689*/ /*684,689*/
    this.state; /*1048,1063*/ /*1048,1063*/
    this.busy; /*1098,1105*/ /*1098,1105*/
    this['is-a' /*1138,1148*/]; /*1138,1148*/
    var _t1 = document.createElement('ng-directive'); /*837,853*/
    _t1.addEventListener(/*697,704*/ 'click', ($event /*T:EP*/): any => {
      (this.onClick(/*708,715*/ $event /*716,722*/) /*708,723*/,
        this
          .track /*725,730*/
          ()); /*725,732*/ /*708,732*/
    }); /*697,732*/
    window.addEventListener(/*740,755*/ 'resize', ($event /*T:EP*/): any => {
      this
        .onResize /*759,767*/
        (); /*759,769*/
    }); /*740,769*/
    document.addEventListener(/*777,802*/ 'keydown.escape', ($event /*T:EP*/): any => {
      this
        .close /*806,811*/
        (); /*806,813*/
    }); /*777,813*/
    _t1.addEventListener(/*1186,1191*/ 'focus', ($event /*T:EP*/): any => {
      this.onFocus(
        /*1228,1235*/ $event /*1196,1202*/.target /*1203,1209*/ /*1196,1209*/,
        'literal' /*1213,1222*/,
      ); /*1228,1235*/
    }); /*1171,1225*/
  }
}

/*tcb2*/
function _tcb2(this: i0.SecureLinkDirective) {
  if (true) {
  }
  if (true /*hostBindingsBlockGuard*/) {
    this.url; /*1584,1587*/ /*1584,1587*/
    this.html; /*1606,1610*/ /*1606,1610*/
    this.css; /*1630,1633*/ /*1630,1633*/
  }
}

/*tcb3*/
function _tcb3(this: i0.AnyHostDirective) {
  if (true) {
  }
  if (true /*hostBindingsBlockGuard*/) {
    this.url; /*1773,1776*/ /*1773,1776*/
    this.url; /*1794,1797*/ /*1794,1797*/
    this.html; /*1813,1817*/ /*1813,1817*/
  }
}

/*tcb4*/
function _tcb4(this: i0.AnimatedHostComponent) {
  if (true) {
  }
  if (true /*hostBindingsBlockGuard*/) {
    this.state; /*2109,2114*/ /*2109,2114*/
    this.leaveClass; /*2215,2225*/ /*2215,2225*/
    ($event: i1.AnimationEvent /*T:EP*/): any => {
      this.onDone(/*2138,2144*/ $event /*2145,2151*/); /*2138,2152*/
    };
    ($event: i2.AnimationCallbackEvent /*T:EP*/): any => {
      this.onLeave(/*2252,2259*/ $event /*2260,2266*/); /*2252,2267*/
    };
  }
}

/* Diagnostics:
 - (1098, 1105) Can't bind to 'is-busy' since it isn't a known property of 'ng-directive'.
 - (1763, 1769) Can't bind to 'href' since it isn't a known property of 'ng-directive'.
 - (1801, 1809) Can't bind to 'srcdoc' since it isn't a known property of 'ng-directive'.
*/

```

# /out/host.ts
```ts
import { Component, Directive, HostBinding, HostListener } from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

const _c0 = (a0: any, a1: any): any => [a0, a1];
const _c1 = (a0: any): any => ({ width: a0 });

// Host bindings compile as a host binding job: safe reads, pure functions for literals,
// styling, attributes, listeners with global targets, and static attributes.
export class HostJobDirective {
  user: { name: string } | null = null;
  first = 1;
  second = 2;
  label = '';
  describedBy = '';
  width = 0;
  classes = '';
  height = 0;
  isActive = false;
  index = 0;

  state = 'idle';
  busy = false;
  ['is-a'] = true;

  onFocus(target: unknown, literal: string) {}

  onClick(event: Event) {}
  track() {}
  onResize() {}
  close() {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<HostJobDirective, never> = function HostJobDirective_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || HostJobDirective)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    HostJobDirective,
    '[hostJob]',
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
      type: HostJobDirective,
      selectors: [['', 'hostJob', '']],
      hostAttrs: ['role', 'button', 1, 'base', 'other', 2, 'display', 'block', 'color', 'red'],
      hostVars: 22,
      hostBindings: function HostJobDirective_HostBindings(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵlistener(
            'click',
            function HostJobDirective_click_HostBindingHandler($event: any): any {
              ctx.onClick($event);
              return ctx.track();
            },
          )(
            'resize',
            function HostJobDirective_resize_HostBindingHandler(): any {
              return ctx.onResize();
            },
            i0.ɵɵresolveWindow,
          )(
            'keydown.escape',
            function HostJobDirective_keydown_escape_HostBindingHandler(): any {
              return ctx.close();
            },
            i0.ɵɵresolveDocument,
          )('focus', function HostJobDirective_focus_HostBindingHandler($event: any): any {
            return ctx.onFocus($event.target, 'literal');
          });
        }
        if (rf & 2) {
          i0.ɵɵdomProperty('title', ctx.user?.name)('tabIndex', ctx.index)('is-busy', ctx.busy);
          i0.ɵɵattribute('data-items', i0.ɵɵpureFunction2(17, _c0, ctx.first, ctx.second))(
            'aria-label',
            ctx.label,
          )('aria-describedby', ctx.describedBy)('data-state', ctx.state);
          i0.ɵɵstyleMap(i0.ɵɵpureFunction1(20, _c1, ctx.width));
          i0.ɵɵclassMap(ctx.classes);
          i0.ɵɵstyleProp('height', ctx.height, 'px');
          i0.ɵɵclassProp('active', ctx.isActive)('is-a', ctx['is-a']);
        }
      },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        HostJobDirective,
        [
          {
            type: Directive,
            args: [
              {
                selector: '[hostJob]',
                host: {
                  'role': 'button',
                  'class': 'base other',
                  'style': 'display: block; color: red',
                  '[title]': 'user?.name',
                  '[attr.data-items]': '[first, second]',
                  '[attr.aria-label]': 'label',
                  '[aria-describedby]': 'describedBy',
                  '[style]': '{width: width}',
                  '[class]': 'classes',
                  '[style.height.px]': 'height',
                  '[class.active]': 'isActive',
                  '[tabindex]': 'index',
                  '(click)': 'onClick($event); track()',
                  '(window:resize)': 'onResize()',
                  '(document:keydown.escape)': 'close()',
                },
              },
            ],
          },
        ],
        null,
        {
          state: [{ type: HostBinding, args: ['attr.data-state'] }],
          busy: [{ type: HostBinding, args: ['is-busy'] }],
          'is-a': [{ type: HostBinding, args: ['class.is-a'] }],
          onFocus: [{ type: HostListener, args: ['focus', ['$event.target', '"literal"']] }],
        },
      );
  }
}

// Security-sensitive host bindings: the sanitizer depends on the elements the selector can
// match (an `<a>` host makes `href` a URL; an unknown host defers to the runtime).
export class SecureLinkDirective {
  url = '';
  html = '';
  css = '';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<SecureLinkDirective, never> =
    function SecureLinkDirective_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || SecureLinkDirective)();
    };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    SecureLinkDirective,
    'a[secureLink]',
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
      type: SecureLinkDirective,
      selectors: [['a', 'secureLink', '']],
      hostVars: 3,
      hostBindings: function SecureLinkDirective_HostBindings(rf: number, ctx: any): any {
        if (rf & 2) {
          i0.ɵɵdomProperty('href', ctx.url, i0.ɵɵsanitizeUrlOrResourceUrl)(
            'innerHTML',
            ctx.html,
            i0.ɵɵsanitizeHtml,
          );
          i0.ɵɵattribute('style', ctx.css, i0.ɵɵsanitizeStyle);
        }
      },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        SecureLinkDirective,
        [
          {
            type: Directive,
            args: [
              {
                selector: 'a[secureLink]',
                host: { '[href]': 'url', '[innerHtml]': 'html', '[attr.style]': 'css' },
              },
            ],
          },
        ],
        null,
        null,
      );
  }
}

export class AnyHostDirective {
  url = '';
  html = '';
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<AnyHostDirective, never> = function AnyHostDirective_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || AnyHostDirective)();
  };
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    AnyHostDirective,
    '[anyHost]',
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
      type: AnyHostDirective,
      selectors: [['', 'anyHost', '']],
      hostVars: 3,
      hostBindings: function AnyHostDirective_HostBindings(rf: number, ctx: any): any {
        if (rf & 2) {
          i0.ɵɵdomProperty('href', ctx.url, i0.ɵɵsanitizeUrlOrResourceUrl)(
            'srcdoc',
            ctx.html,
            i0.ɵɵsanitizeHtml,
          );
          i0.ɵɵattribute('src', ctx.url, i0.ɵɵsanitizeUrlOrResourceUrl);
        }
      },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        AnyHostDirective,
        [
          {
            type: Directive,
            args: [
              {
                selector: '[anyHost]',
                host: { '[href]': 'url', '[attr.src]': 'url', '[srcdoc]': 'html' },
              },
            ],
          },
        ],
        null,
        null,
      );
  }
}

// Animations on a component host: legacy triggers become synthetic host bindings and
// `animate.*` bindings become animation instructions.
export class AnimatedHostComponent {
  state = 'in';
  leaveClass = 'out';
  onDone(event: unknown) {}
  onLeave(event: unknown) {}
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<AnimatedHostComponent, never> =
    function AnimatedHostComponent_Factory(__ngFactoryType__: any): any {
      return new (__ngFactoryType__ || AnimatedHostComponent)();
    };
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    AnimatedHostComponent,
    'animated-host',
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
      type: AnimatedHostComponent,
      selectors: [['animated-host']],
      hostVars: 1,
      hostBindings: function AnimatedHostComponent_HostBindings(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵsyntheticHostListener(
            '@fade.done',
            function AnimatedHostComponent_animation_fade_done_HostBindingHandler(
              $event: any,
            ): any {
              return ctx.onDone($event);
            },
          );
          i0.ɵɵanimateLeaveListener(function AnimatedHostComponent_animateleave_HostBindingHandler(
            $event: any,
          ): any {
            return ctx.onLeave($event);
          });
          i0.ɵɵanimateLeave(function AnimatedHostComponent_HostBindings_animateleave_cb(): any {
            return ctx.leaveClass;
          });
          i0.ɵɵanimateEnter('enter-class');
        }
        if (rf & 2) {
          i0.ɵɵsyntheticHostProperty('@fade', ctx.state);
        }
      },
      decls: 0,
      vars: 0,
      template: function AnimatedHostComponent_Template(rf: number, ctx: any): any {},
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        AnimatedHostComponent,
        [
          {
            type: Component,
            args: [
              {
                selector: 'animated-host',
                template: '',
                host: {
                  '[@fade]': 'state',
                  '(@fade.done)': 'onDone($event)',
                  'animate.enter': 'enter-class',
                  '[animate.leave]': 'leaveClass',
                  '(animate.leave)': 'onLeave($event)',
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
((): any => {
  (typeof ngDevMode === 'undefined' || ngDevMode) &&
    i0.ɵsetClassDebugInfo(AnimatedHostComponent, {
      className: 'AnimatedHostComponent',
      filePath: 'host.ts',
      lineNumber: 84,
    });
})();

```

# /tsconfig.ngdiag.json
```json
{
  "tsconfigPath": "/tsconfig.json",
  "diagnostics": [
    {
      "filePath": "/host.ts",
      "category": "error",
      "code": 8002,
      "messageText": "Can't bind to 'is-busy' since it isn't a known property of 'ng-directive'. Find more at https://next.angular.dev/errors/NG8002",
      "span": {
        "start": 1098,
        "end": 1105
      }
    },
    {
      "filePath": "/host.ts",
      "category": "error",
      "code": 8002,
      "messageText": "Can't bind to 'href' since it isn't a known property of 'ng-directive'. Find more at https://next.angular.dev/errors/NG8002",
      "span": {
        "start": 1763,
        "end": 1769
      }
    },
    {
      "filePath": "/host.ts",
      "category": "error",
      "code": 8002,
      "messageText": "Can't bind to 'srcdoc' since it isn't a known property of 'ng-directive'. Find more at https://next.angular.dev/errors/NG8002",
      "span": {
        "start": 1801,
        "end": 1809
      }
    }
  ]
}

```