# /out/pkg/demo.ts
```ts
import {
  Component,
  Directive,
  Injectable,
  Input,
  NgModule,
  Pipe,
  PipeTransform,
} from '@angular/core';
// @ts-ignore
import * as i0 from '@angular/core';

let _forTrack0 = ($index: number, $item: any): any => $item.path;
function Demo_For_2_Template(rf: number, ctx: any): any {
  if (rf & 1) {
    i0.ɵɵelementStart(0, 'a', 1);
    i0.ɵɵtext(1);
    i0.ɵɵpipe(2, 'shout');
    i0.ɵɵelementEnd();
  }
  if (rf & 2) {
    const link_r1: any = ctx.$implicit;
    i0.ɵɵproperty('navItem', link_r1.path);
    i0.ɵɵadvance();
    i0.ɵɵtextInterpolate1(' ', i0.ɵɵpipeBind1(2, 2, link_r1.label), ' ');
  }
}

export interface Link {
  path: string;
  label: string;
}

export class LinkService {
  links: Link[] = [];
  /** @nocollapse */
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<LinkService, never> = function LinkService_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || LinkService)();
  };
  /** @nocollapse */
  // @ts-ignore
  static ɵprov: i0.ɵɵInjectableDeclaration<any> =
    // @ts-ignore
    /** @pureOrBreakMyCode */ i0.ɵɵdefineInjectable({
      token: LinkService,
      factory: LinkService.ɵfac,
      providedIn: 'root',
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        LinkService,
        [{ type: Injectable, args: [{ providedIn: 'root' }] }],
        null,
        null,
      );
  }
}

export class NavItem {
  navItem = '';
  /** @nocollapse */
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<NavItem, never> = function NavItem_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || NavItem)();
  };
  /** @nocollapse */
  // @ts-ignore
  static ɵdir: i0.ɵɵDirectiveDeclaration<
    NavItem,
    '[navItem]',
    never,
    { 'navItem': { 'alias': 'navItem'; 'required': false } },
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /** @pureOrBreakMyCode */ i0.ɵɵdefineDirective({
      type: NavItem,
      selectors: [['', 'navItem', '']],
      inputs: { navItem: 'navItem' },
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        NavItem,
        [{ type: Directive, args: [{ selector: '[navItem]' }] }],
        null,
        { navItem: [{ type: Input }] },
      );
  }
}

export class ShoutPipe implements PipeTransform {
  transform(value: string): string {
    return value.toUpperCase();
  }
  /** @nocollapse */
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<ShoutPipe, never> = function ShoutPipe_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || ShoutPipe)();
  };
  /** @nocollapse */
  // @ts-ignore
  static ɵpipe: i0.ɵɵPipeDeclaration<ShoutPipe, 'shout', true> =
    // @ts-ignore
    /** @pureOrBreakMyCode */ i0.ɵɵdefinePipe({ name: 'shout', type: ShoutPipe, pure: true });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(ShoutPipe, [{ type: Pipe, args: [{ name: 'shout' }] }], null, null);
  }
}

export class Demo {
  links: Link[] = [];
  /** @nocollapse */
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<Demo, never> = function Demo_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || Demo)();
  };
  /** @nocollapse */
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<Demo, 'demo', never, {}, {}, never, never, true, never> =
    // @ts-ignore
    /** @pureOrBreakMyCode */ i0.ɵɵdefineComponent({
      type: Demo,
      selectors: [['demo']],
      decls: 5,
      vars: 0,
      consts: (): any => {
        let i18n_0;
        if (typeof ngI18nClosureMode !== 'undefined' && ngI18nClosureMode) {
          /**
           * @suppress {msgDescriptions}
           */
          const MSG_EXTERNAL_835955010419036728$$PKG_DEMO_TS_0 =
            /* @ts-ignore */
            goog.getMsg('Pick a demo');
          i18n_0 = MSG_EXTERNAL_835955010419036728$$PKG_DEMO_TS_0;
        } else {
          /* @ts-ignore */
          i18n_0 = $localize`Pick a demo`;
        }
        return [i18n_0, [1, 'item', 3, 'navItem']];
      },
      template: function Demo_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementStart(0, 'nav');
          i0.ɵɵrepeaterCreate(1, Demo_For_2_Template, 3, 4, 'a', 1, _forTrack0);
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(3, 'p');
          i0.ɵɵi18n(4, 0);
          i0.ɵɵelementEnd();
        }
        if (rf & 2) {
          i0.ɵɵadvance();
          i0.ɵɵrepeater(ctx.links);
        }
      },
      dependencies: i0.ɵɵgetComponentDepsFactory(Demo, [NavItem, ShoutPipe]),
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        Demo,
        [
          {
            type: Component,
            args: [
              {
                selector: 'demo',
                imports: [NavItem, ShoutPipe],
                template:
                  '<nav>\n  @for (link of links; track link.path) {\n    <a [navItem]="link.path"\n       class="item">\n      {{link.label | shout}}\n    </a>\n  }\n</nav>\n<p i18n>Pick a demo</p>',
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
    i0.ɵsetClassDebugInfo(Demo, {
      className: 'Demo',
      filePath: 'pkg/demo.ts',
      lineNumber: 30,
      forbidOrphanRendering: true,
    });
})();

export class DemoControls {
  label = 'Toggle';
  /** @nocollapse */
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<DemoControls, never> = function DemoControls_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || DemoControls)();
  };
  /** @nocollapse */
  // @ts-ignore
  static ɵcmp: i0.ɵɵComponentDeclaration<
    DemoControls,
    'demo-controls',
    never,
    {},
    {},
    never,
    never,
    true,
    never
  > =
    // @ts-ignore
    /** @pureOrBreakMyCode */ i0.ɵɵdefineComponent({
      type: DemoControls,
      selectors: [['demo-controls']],
      decls: 4,
      vars: 2,
      consts: (): any => {
        let i18n_1;
        if (typeof ngI18nClosureMode !== 'undefined' && ngI18nClosureMode) {
          /**
           * @suppress {msgDescriptions}
           */
          const MSG_EXTERNAL_2348040847528975404$$PKG_DEMO_TS_1 =
            /* @ts-ignore */
            goog.getMsg('Controls');
          i18n_1 = MSG_EXTERNAL_2348040847528975404$$PKG_DEMO_TS_1;
        } else {
          /* @ts-ignore */
          i18n_1 = $localize`Controls`;
        }
        return [i18n_1, [1, 'title'], [3, 'title']];
      },
      template: function DemoControls_Template(rf: number, ctx: any): any {
        if (rf & 1) {
          i0.ɵɵelementStart(0, 'span', 1);
          i0.ɵɵi18n(1, 0);
          i0.ɵɵelementEnd();
          i0.ɵɵelementStart(2, 'button', 2);
          i0.ɵɵtext(3);
          i0.ɵɵelementEnd();
        }
        if (rf & 2) {
          i0.ɵɵadvance(2);
          i0.ɵɵproperty('title', ctx.label);
          i0.ɵɵadvance();
          i0.ɵɵtextInterpolate1(' ', ctx.label, ' ');
        }
      },
      encapsulation: 2,
    });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        DemoControls,
        [
          {
            type: Component,
            args: [
              {
                selector: 'demo-controls',
                template: `
    <span class="title"
          i18n>Controls</span>
    <button [title]="label">
      {{label}}
    </button>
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
    i0.ɵsetClassDebugInfo(DemoControls, {
      className: 'DemoControls',
      filePath: 'pkg/demo.ts',
      lineNumber: 44,
      forbidOrphanRendering: true,
    });
})();

export class DemoModule {
  /** @nocollapse */
  // @ts-ignore
  static ɵfac: i0.ɵɵFactoryDeclaration<DemoModule, never> = function DemoModule_Factory(
    __ngFactoryType__: any,
  ): any {
    return new (__ngFactoryType__ || DemoModule)();
  };
  /** @nocollapse */
  // @ts-ignore
  static ɵmod: DemoModule =
    // @ts-ignore
    /** @pureOrBreakMyCode */ i0.ɵɵdefineNgModule({ type: DemoModule });
  /** @nocollapse */
  // @ts-ignore
  static ɵinj: i0.ɵɵInjectorDeclaration<DemoModule> =
    // @ts-ignore
    /** @pureOrBreakMyCode */ i0.ɵɵdefineInjector({ imports: [Demo, DemoControls] });
  static {
    (typeof ngDevMode === 'undefined' || ngDevMode) &&
      i0.ɵsetClassMetadata(
        DemoModule,
        [{ type: NgModule, args: [{ imports: [Demo, DemoControls] }] }],
        null,
        null,
      );
  }
}
(function (): any {
  (typeof ngJitMode === 'undefined' || ngJitMode) &&
    i0.ɵɵsetNgModuleScope(DemoModule, { imports: [Demo, DemoControls] });
})();

```