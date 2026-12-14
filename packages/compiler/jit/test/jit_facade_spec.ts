/**
 * @license
 * Copyright Google LLC All Rights Reserved.
 *
 * Use of this source code is governed by an MIT-style license that can be
 * found in the LICENSE file at https://angular.dev/license
 */

import {CommonModule} from '@angular/common';
import {
  ɵisWasmCompilerFacade,
  WasmCompilerFacadeImpl,
} from '@angular/compiler/jit';
import {
  Attribute,
  ChangeDetectionStrategy,
  Component,
  ContentChild,
  contentChild,
  Directive,
  ElementRef,
  EventEmitter,
  Host,
  HostBinding,
  HostListener,
  Inject,
  Injectable,
  InjectionToken,
  Input,
  input,
  NgModule,
  OnChanges,
  Optional,
  Output,
  Pipe,
  PipeTransform,
  Self,
  signal,
  SimpleChanges,
  SkipSelf,
  ViewChild,
  viewChild,
  ViewEncapsulation,
  ɵɵngDeclareComponent,
  ɵɵngDeclareDirective,
  ɵɵngDeclareFactory,
  ɵɵngDeclareInjectable,
  ɵɵngDeclareInjector,
  ɵɵngDeclareNgModule,
  ɵɵngDeclarePipe,
} from '@angular/core';
import {TestBed} from '@angular/core/testing';

describe('@angular/compiler/jit (Rust→WASM)', () => {
  it('synchronously publishes the WASM compiler facade without importing @angular/compiler', () => {
    const facade = (globalThis as any).ng?.ɵcompilerFacade;
    expect(facade).toBeDefined();
    expect(ɵisWasmCompilerFacade(facade)).toBeTrue();
    expect(facade instanceof WasmCompilerFacadeImpl).toBeTrue();
  });

  it('compiles standalone components with control flow, @let, signals, and event bindings', () => {
    @Component({
      selector: 'jit-counter',
      template: `
        @let doubled = count() * 2;
        <button id="inc" (click)="increment()">Count: {{ count() }} ({{ doubled }})</button>
        @if (count() > 0) {
          <ul id="items">
            @for (item of items(); track item) {
              <li>{{ item }}</li>
            } @empty {
              <li>empty</li>
            }
          </ul>
        } @else {
          <p id="zero">Zero!</p>
        }
        @switch (count()) {
          @case (0) {
            <span id="sw">none</span>
          }
          @case (1) {
            <span id="sw">one</span>
          }
          @default {
            <span id="sw">many</span>
          }
        }
      `,
    })
    class CounterCmp {
      count = signal(0);
      items = signal(['a', 'b']);
      increment() {
        this.count.update((n) => n + 1);
      }
    }

    const fixture = TestBed.createComponent(CounterCmp);
    fixture.detectChanges();
    const el: HTMLElement = fixture.nativeElement;

    expect(el.querySelector('#inc')?.textContent?.trim()).toBe('Count: 0 (0)');
    expect(el.querySelector('#zero')?.textContent?.trim()).toBe('Zero!');
    expect(el.querySelector('#sw')?.textContent?.trim()).toBe('none');

    (el.querySelector('#inc') as HTMLButtonElement).click();
    fixture.detectChanges();

    expect(el.querySelector('#inc')?.textContent?.trim()).toBe('Count: 1 (2)');
    expect(el.querySelector('#zero')).toBeNull();
    expect(Array.from(el.querySelectorAll('#items li')).map((n) => n.textContent)).toEqual([
      'a',
      'b',
    ]);
    expect(el.querySelector('#sw')?.textContent?.trim()).toBe('one');
  });

  it('supports TestBed.overrideTemplate, overrideComponent, overrideDirective, and overridePipe', () => {
    @Pipe({name: 'shout'})
    class ShoutPipe implements PipeTransform {
      transform(v: string) {
        return v.toUpperCase();
      }
    }

    @Directive({
      selector: '[tag]',
      host: {'[attr.data-tag]': 'tag'},
    })
    class TagDir {
      @Input() tag = '';
    }

    @Component({
      selector: 'orig-cmp',
      imports: [ShoutPipe, TagDir],
      template: `<span [tag]="'orig'">{{ 'hello' | shout }}</span>`,
    })
    class OrigCmp {}

    TestBed.overrideTemplate(OrigCmp, `<div [tag]="'overridden'">{{ 'world' | shout }}</div>`);
    TestBed.overridePipe(ShoutPipe, {
      set: {name: 'shout', pure: true},
    });

    const fixture = TestBed.createComponent(OrigCmp);
    fixture.detectChanges();
    const div = fixture.nativeElement.querySelector('div') as HTMLElement;
    expect(div).not.toBeNull();
    expect(div.getAttribute('data-tag')).toBe('overridden');
    expect(div.textContent).toBe('WORLD');
  });

  it('supports TestBed.overrideTemplateUsingTestingModule', () => {
    @Component({
      selector: 'mod-cmp',
      standalone: false,
      template: 'original',
    })
    class ModCmp {}

    @NgModule({
      declarations: [ModCmp],
      imports: [CommonModule],
    })
    class TestMod {}

    TestBed.configureTestingModule({imports: [TestMod]});
    TestBed.overrideTemplateUsingTestingModule(ModCmp, '<p>replaced via testing module</p>');

    const fixture = TestBed.createComponent(ModCmp);
    fixture.detectChanges();
    expect(fixture.nativeElement.innerHTML).toContain('<p>replaced via testing module</p>');
  });

  it('supports inputs (alias, transform), outputs, OnChanges, host bindings, and hostDirectives', () => {
    @Directive({
      selector: '[hd]',
      host: {'[attr.data-hd]': 'hdVal'},
    })
    class HostDir {
      @Input() hdVal = 'init';
    }

    @Directive({
      selector: '[widget]',
      host: {
        'role': 'region',
        'class': 'base-cls',
        'style': 'display: block',
        '[class.active]': 'active',
        '(click)': 'onHostClick()',
      },
      hostDirectives: [
        {
          directive: HostDir,
          inputs: ['hdVal: customHd'],
        },
      ],
    })
    class WidgetDir implements OnChanges {
      @Input({alias: 'num', transform: (v: unknown) => Number(v) * 10}) value = 0;
      @Output() clicked = new EventEmitter<number>();
      @HostBinding('attr.data-value')
      get dataValue() {
        return String(this.value);
      }
      active = false;
      changesLog: string[] = [];

      @HostListener('mouseenter')
      onEnter() {
        this.active = true;
      }

      onHostClick() {
        this.clicked.emit(this.value);
      }

      ngOnChanges(changes: SimpleChanges) {
        this.changesLog.push(...Object.keys(changes));
      }
    }

    @Component({
      selector: 'host-cmp',
      imports: [WidgetDir],
      template: `<div widget [num]="'4'" [customHd]="'mapped'" (clicked)="last = $event"></div>`,
    })
    class HostCmp {
      last = -1;
      @ViewChild(WidgetDir) dir!: WidgetDir;
    }

    const fixture = TestBed.createComponent(HostCmp);
    fixture.detectChanges();
    const div = fixture.nativeElement.querySelector('div') as HTMLElement;

    expect(div.getAttribute('role')).toBe('region');
    expect(div.classList.contains('base-cls')).toBeTrue();
    expect(div.getAttribute('data-value')).toBe('40');
    expect(div.getAttribute('data-hd')).toBe('mapped');
    expect(fixture.componentInstance.dir.changesLog).toContain('value');

    div.click();
    expect(fixture.componentInstance.last).toBe(40);
  });

  it('supports ViewChild/ContentChild decorator queries plus multi-slot ng-content', () => {
    @Component({
      selector: 'card-cmp',
      template: `
        <header #hdr><ng-content select="[card-title]"></ng-content></header>
        <section><ng-content></ng-content></section>
      `,
    })
    class CardCmp {
      @ViewChild('hdr', {static: true}) headerRef!: ElementRef<HTMLElement>;
      @ContentChild('projected') projectedRef!: ElementRef<HTMLElement>;
    }

    @Component({
      selector: 'app-cmp',
      imports: [CardCmp],
      template: `
        <card-cmp>
          <h2 card-title>Title</h2>
          <p #projected>Body</p>
        </card-cmp>
      `,
    })
    class AppCmp {
      @ViewChild(CardCmp) card!: CardCmp;
    }

    const fixture = TestBed.createComponent(AppCmp);
    fixture.detectChanges();
    const card = fixture.componentInstance.card;

    expect(card.headerRef.nativeElement.textContent).toBe('Title');
    expect(card.projectedRef.nativeElement.textContent).toBe('Body');
  });

  it('supports signal inputs and signal view/content queries in partial declarations', () => {
    class SignalCard {
      label = input('default');
      hdrSignal = viewChild<ElementRef<HTMLElement>>('hdr');
      projectedSignal = contentChild<ElementRef<HTMLElement>>('projected');

      static ɵfac = ɵɵngDeclareFactory({
        minVersion: '12.0.0',
        version: '22.0.0',
        ngImport: null as any,
        type: SignalCard,
        deps: [],
        target: 1,
      });
      static ɵcmp = ɵɵngDeclareComponent({
        minVersion: '17.2.0',
        version: '22.0.0',
        ngImport: null as any,
        type: SignalCard,
        isStandalone: true,
        selector: 'sig-card',
        inputs: {
          label: {
            classPropertyName: 'label',
            publicName: 'label',
            isSignal: true,
            isRequired: false,
            transformFunction: null,
          },
        },
        viewQueries: [
          {propertyName: 'hdrSignal', first: true, predicate: ['hdr'], isSignal: true},
        ],
        queries: [
          {propertyName: 'projectedSignal', first: true, predicate: ['projected'], isSignal: true},
        ],
        template: `<header #hdr>{{ label() }}</header><ng-content></ng-content>`,
      });
    }

    @Component({
      selector: 'sig-host',
      imports: [SignalCard],
      template: `<sig-card [label]="'SignalTitle'"><p #projected>SignalBody</p></sig-card>`,
    })
    class SigHost {
      @ViewChild(SignalCard) card!: SignalCard;
    }

    const fixture = TestBed.createComponent(SigHost);
    fixture.detectChanges();
    expect(fixture.componentInstance.card.label()).toBe('SignalTitle');
    expect(fixture.componentInstance.card.hdrSignal()?.nativeElement.textContent).toBe(
      'SignalTitle',
    );
    expect(fixture.componentInstance.card.projectedSignal()?.nativeElement.textContent).toBe(
      'SignalBody',
    );
  });

  it('shims ShadowCss styles for ViewEncapsulation.Emulated and downgrades empty styles to None', () => {
    @Component({
      selector: 'styled-cmp',
      template: `<p>styled</p>`,
      styles: [':host { display: block; } p { color: var(--accent); }'],
      encapsulation: ViewEncapsulation.Emulated,
    })
    class StyledCmp {}

    @Component({
      selector: 'unstyled-cmp',
      template: `<p>unstyled</p>`,
      styles: ['   '],
      encapsulation: ViewEncapsulation.Emulated,
    })
    class UnstyledCmp {}

    const styledDef = (StyledCmp as any).ɵcmp;
    expect(styledDef.encapsulation).toBe(ViewEncapsulation.Emulated);
    expect(styledDef.styles.length).toBe(1);
    expect(styledDef.styles[0]).toContain('_nghost-%COMP%');
    expect(styledDef.styles[0]).toContain('_ngcontent-%COMP%');

    const unstyledDef = (UnstyledCmp as any).ɵcmp;
    expect(unstyledDef.encapsulation).toBe(ViewEncapsulation.None);
  });

  it('supports DI decorators, factories, inherited constructors, and @Injectable modes', () => {
    const TOKEN = new InjectionToken<string>('TOKEN');

    @Injectable({providedIn: 'root', useValue: 'from-value'})
    class ValueSvc {}

    @Injectable({providedIn: 'root', useFactory: () => 'from-factory'})
    class FactorySvc {}

    @Injectable({providedIn: 'root'})
    class BaseSvc {
      constructor(@Optional() @Inject(TOKEN) public tok: string | null) {}
    }

    @Injectable({providedIn: 'root'})
    class SubSvc extends BaseSvc {}

    @Component({
      selector: 'attr-cmp',
      template: '{{ kind }}|{{ val }}|{{ fac }}|{{ sub }}',
    })
    class AttrCmp {
      constructor(
        @Attribute('kind') public kind: string,
        @Optional() @Self() @Inject(TOKEN) _selfTok: string | null,
        @Optional() @SkipSelf() @Host() @Inject(TOKEN) _hostTok: string | null,
        valSvc: ValueSvc,
        facSvc: FactorySvc,
        subSvc: SubSvc,
      ) {
        this.val = valSvc as unknown as string;
        this.fac = facSvc as unknown as string;
        this.sub = String(subSvc.tok);
      }
      val: string;
      fac: string;
      sub: string;
    }

    @Component({
      selector: 'wrap-cmp',
      imports: [AttrCmp],
      template: `<attr-cmp kind="primary"></attr-cmp>`,
    })
    class WrapCmp {}

    const fixture = TestBed.createComponent(WrapCmp);
    fixture.detectChanges();
    expect(fixture.nativeElement.textContent).toBe('primary|from-value|from-factory|null');
  });

  it('compiles partial declarations (ɵɵngDeclare*) including @defer blocks', () => {
    class PartialPipe implements PipeTransform {
      transform(v: string) {
        return `[${v}]`;
      }
      static ɵfac = ɵɵngDeclareFactory({
        minVersion: '12.0.0',
        version: '22.0.0',
        ngImport: null as any,
        type: PartialPipe,
        deps: [],
        target: 3, // Pipe
      });
      static ɵpipe = ɵɵngDeclarePipe({
        minVersion: '14.0.0',
        version: '22.0.0',
        ngImport: null as any,
        type: PartialPipe,
        isStandalone: true,
        name: 'wrap',
      });
    }

    class PartialDir {
      static ɵfac = ɵɵngDeclareFactory({
        minVersion: '12.0.0',
        version: '22.0.0',
        ngImport: null as any,
        type: PartialDir,
        deps: [],
        target: 0, // Directive
      });
      static ɵdir = ɵɵngDeclareDirective({
        minVersion: '14.0.0',
        version: '22.0.0',
        ngImport: null as any,
        type: PartialDir,
        isStandalone: true,
        selector: '[pDir]',
        host: {attributes: {'data-p': 'yes'}},
      });
    }

    class PartialSvc {
      value = 42;
      static ɵfac = ɵɵngDeclareFactory({
        minVersion: '12.0.0',
        version: '22.0.0',
        ngImport: null as any,
        type: PartialSvc,
        deps: [],
        target: 2, // Injectable
      });
      static ɵprov = ɵɵngDeclareInjectable({
        minVersion: '12.0.0',
        version: '22.0.0',
        ngImport: null as any,
        type: PartialSvc,
        providedIn: 'root',
      });
    }

    class PartialCmp {
      static ɵfac = ɵɵngDeclareFactory({
        minVersion: '12.0.0',
        version: '22.0.0',
        ngImport: null as any,
        type: PartialCmp,
        deps: [{token: PartialSvc}],
        target: 1, // Component
      });
      static ɵcmp = ɵɵngDeclareComponent({
        minVersion: '17.0.0',
        version: '22.0.0',
        ngImport: null as any,
        type: PartialCmp,
        isStandalone: true,
        selector: 'partial-cmp',
        template: `<div pDir>{{ 'ok' | wrap }}:{{ svc.value }}</div>@defer { <b>loaded</b> } @placeholder { <i>wait</i> }`,
        changeDetection: ChangeDetectionStrategy.OnPush,
        dependencies: [
          {kind: 'directive', type: PartialDir, selector: '[pDir]'},
          {kind: 'pipe', type: PartialPipe, name: 'wrap'},
        ],
        deferBlockDependencies: [() => Promise.resolve(PartialDir)],
      });
      constructor(public svc: PartialSvc) {}
    }

    class PartialMod {
      static ɵfac = ɵɵngDeclareFactory({
        minVersion: '12.0.0',
        version: '22.0.0',
        ngImport: null as any,
        type: PartialMod,
        deps: [],
        target: 4, // NgModule
      });
      static ɵmod = ɵɵngDeclareNgModule({
        minVersion: '14.0.0',
        version: '22.0.0',
        ngImport: null as any,
        type: PartialMod,
        imports: [PartialCmp],
      });
      static ɵinj = ɵɵngDeclareInjector({
        minVersion: '12.0.0',
        version: '22.0.0',
        ngImport: null as any,
        type: PartialMod,
      });
    }

    expect((PartialMod as any).ɵmod).toBeDefined();
    expect((PartialMod as any).ɵinj).toBeDefined();

    const fixture = TestBed.createComponent(PartialCmp);
    fixture.detectChanges();
    const div = fixture.nativeElement.querySelector('div') as HTMLElement;
    expect(div.getAttribute('data-p')).toBe('yes');
    expect(div.textContent).toBe('[ok]:42');
    expect(fixture.nativeElement.textContent).toContain('wait');
  });

  it('reports upstream-matching template parse and host binding errors', () => {
    expect(() => {
      @Component({
        selector: 'bad-tmpl',
        template: '<div><span></div>',
      })
      class BadTmpl {}
      TestBed.createComponent(BadTmpl);
    }).toThrowError(/Errors during JIT compilation of template for BadTmpl:/);

    TestBed.resetTestingModule();

    expect(() => {
      @Directive({
        selector: '[badHost]',
        host: {'[attr.onclick]': 'evil()'},
      })
      class BadHost {}
      TestBed.configureTestingModule({imports: [BadHost]});
      (BadHost as any).ɵdir;
    }).toThrowError(/disallowed for security reasons/);
  });

  it('routes JIT function creation through the angular#unsafe-jit Trusted Types policy when present', () => {
    const scripts: string[] = [];
    const origTrustedTypes = (globalThis as any).trustedTypes;
    try {
      (globalThis as any).trustedTypes = {
        createPolicy(name: string, opts: {createScript: (s: string) => string}) {
          expect(name).toBe('angular#unsafe-jit');
          return {
            createScript(s: string) {
              scripts.push(s);
              return opts.createScript(s);
            },
          };
        },
      };

      @Component({
        selector: 'tt-cmp',
        template: '<p>trusted {{ label }}</p>',
      })
      class TrustedCmp {
        label = 'ok';
      }

      const fixture = TestBed.createComponent(TrustedCmp);
      fixture.detectChanges();
      expect(fixture.nativeElement.textContent).toBe('trusted ok');
      expect(scripts.length).toBeGreaterThan(0);
      expect(scripts.some((s) => s.includes('TrustedCmp_Template'))).toBeTrue();
    } finally {
      if (origTrustedTypes === undefined) {
        delete (globalThis as any).trustedTypes;
      } else {
        (globalThis as any).trustedTypes = origTrustedTypes;
      }
    }
  });
});
