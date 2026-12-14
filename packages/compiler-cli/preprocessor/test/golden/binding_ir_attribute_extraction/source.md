# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["extraction.ts"]
}
```

# /extraction.ts
```ts
import { Component, Directive, EventEmitter, Input, Output } from '@angular/core';

@Directive({ selector: '[dir]' })
export class Dir {
  @Input() dir: unknown;
  @Input() value: unknown;
  @Output() valueChange = new EventEmitter<unknown>();
}

@Directive({ selector: '[appFor]' })
export class AppFor {
  @Input() appForOf: unknown;
}

// The consts of each element-like op, in upstream's order: attributes (with namespaces and
// trusted values), `ngProjectAs`, classes, styles, bindings (listeners, then properties), the
// structural directive attributes of a template, then i18n attributes.
@Component({
  selector: 'extraction-cmp',
  imports: [Dir, AppFor],
  template: `
    <div id="a" class="one  two" style="width: 1px; height: 2px" [title]="title"
         (click)="onClick()" [(value)]="value" dir="x" [class.active]="on" [style.color]="color"></div>
    <div class="first" class="second" style="color: red" style="color: blue"></div>
    <span ngProjectAs="[slot=one]" data-x="y"></span>
    <iframe src="https://angular.dev/embed" srcdoc="<b>x</b>"></iframe>
    <li *appFor="let item of items; let i = index" class="row" [title]="item" (click)="onClick()"
        [attr.aria-label]="title" dir>{{ item }}</li>
    <ng-template dir [value]="value" (valueChange)="onChange($event)" [class.x]="on" title="t"
                 [attr.role]="title"></ng-template>
    <section ngNonBindable title="{{ raw }}"><b>{{ raw }}</b></section>
    <ng-container ngNonBindable><i>{{ raw }}</i></ng-container>
    <p [style.width]="" [class.empty]=""></p>
    <p [title]="title" i18n-title>localized binding</p>
    @if (on) {
      <div class="cond" data-flag dir [value]="value" (click)="onClick()" [attr.x]="title"></div>
    } @else if (title) {
      <ng-template dir></ng-template>
    }
    @for (item of items; track item) {
      <li class="item" [value]="item"></li>
    } @empty {
      <p class="empty" style="color: gray"></p>
    }
    <ng-content select="header" ngProjectAs=".projected" title="slot"></ng-content>
    <ng-content></ng-content>
  `,
})
export class ExtractionCmp {
  title = 'title';
  color = 'red';
  on = true;
  value: unknown = 1;
  raw = 'raw';
  items = [1, 2, 3];
  onClick() {}
  onChange(value: unknown) {}
}

// Host attributes are collected into `hostAttrs` (classes and styles after their markers);
// host listeners are not const-collected.
@Directive({
  selector: '[hostDir]',
  host: {
    'role': 'button',
    'class': 'host-a host-b',
    'style': 'display: block',
    '[attr.aria-label]': 'label',
    '[class.on]': 'on',
    '(click)': 'onClick()',
  },
})
export class HostDir {
  label = 'label';
  on = true;
  onClick() {}
}
```
