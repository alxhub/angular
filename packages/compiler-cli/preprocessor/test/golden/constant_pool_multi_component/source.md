# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["components.ts"]
}
```

# /components.ts
```ts
import { Component, Directive, ViewChild, ContentChildren, ElementRef, QueryList } from '@angular/core';

// One constant pool serves the whole file: `_c0`, `_c1`, ... continue across components, and an
// equivalent constant (the same literal, pure function or query predicate) is shared.
@Component({
  selector: 'first-cmp',
  template: `
    <div [title]="[a, b]" [id]="{x: a}"></div>
    <ng-content select="header"></ng-content><ng-content></ng-content>
    <span [class]="/ab+c/i.test(a) ? 'yes' : 'no'"></span>
  `,
  styles: ['.a-long-selector-that-is-shared-across-components { color: red; display: block; }'],
})
export class FirstCmp {
  @ViewChild('ref') ref!: ElementRef;
  a = 1;
  b = 2;
}

@Component({
  selector: 'second-cmp',
  template: `
    <div [title]="[a, b]" [lang]="[b, a, b]"></div>
    <ng-content select="header"></ng-content><ng-content></ng-content>
    <p [class]="/ab+c/i.test(b) ? 'yes' : 'no'"></p>
  `,
  styles: ['.a-long-selector-that-is-shared-across-components { color: red; display: block; }'],
})
export class SecondCmp {
  @ContentChildren('ref') refs!: QueryList<ElementRef>;
  a = 1;
  b = 2;
}

@Directive({
  selector: '[thirdDir]',
  host: {'[attr.data-pair]': '[a, b]', '[attr.data-obj]': '{x: a}'},
})
export class ThirdDir {
  @ViewChild('ref') ref!: ElementRef;
  a = 1;
  b = 2;
}
```
