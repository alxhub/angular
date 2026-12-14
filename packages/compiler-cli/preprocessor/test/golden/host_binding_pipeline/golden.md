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