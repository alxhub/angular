# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["dom_only.ts"]
}
```

# /dom_only.ts
```ts
import { Component, Directive, Input } from '@angular/core';

@Directive({ selector: '[highlight]' })
export class Highlight {
  @Input() highlight = '';
}

// Standalone and no directive matches anywhere in the template: DOM-only instructions for
// elements, containers (`ɵɵdomElementContainer*`), templates, listeners and properties.
// Legacy animation bindings and listeners keep the full instructions.
@Component({
  selector: 'dom-only-cmp',
  template: `
    <ng-container><span (click)="onClick($event)" [tabindex]="index" [innerHtml]="html"></span></ng-container>
    <ng-container></ng-container>
    <ng-container #ref></ng-container>
    <ng-template #tpl><b title="static">template</b></ng-template>
    <div [@fade]="state" (@fade.done)="onDone()"></div>
    @defer (on idle) {
      <i>deferred</i>
    } @placeholder {
      <ng-container>placeholder</ng-container>
    }
  `,
})
export class DomOnlyCmp {
  index = 1;
  html = '';
  label = '';
  state = 'in';
  onClick(e: Event) {}
  onDone() {}
}

// Two-way bindings have no DOM-only variant.
@Component({
  selector: 'two-way-cmp',
  template: `<input [(ngModelLike)]="value" />`,
})
export class TwoWayCmp {
  value = '';
}

// Importing a directive that matches nothing in the template still compiles DOM-only:
// only directives the template actually uses count as directive dependencies.
@Component({
  selector: 'unused-import-cmp',
  imports: [Highlight],
  template: `<ng-container><p [title]="label">unused</p></ng-container>`,
})
export class UnusedImportCmp {
  label = '';
}

// A matching directive disables DOM-only mode.
@Component({
  selector: 'used-import-cmp',
  imports: [Highlight],
  template: `<ng-container><p highlight="x" [title]="label">used</p></ng-container>`,
})
export class UsedImportCmp {
  label = '';
}
```
