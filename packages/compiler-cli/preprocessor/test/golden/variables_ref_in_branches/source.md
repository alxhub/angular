# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["ref_branches.ts"]
}
```

# /ref_branches.ts
```ts
import { Component } from '@angular/core';

// The same local reference name declared in sibling `@if`/`@else` views resolves to the reference
// in its own view.
@Component({
  selector: 'ref-branches-cmp',
  template: `
    @if (cond) {
      <input #box (keyup)="log(box.value)" /> {{ box.value }}
    } @else {
      <input #box (keyup)="log(box.value)" /> {{ box.value }}
    }
  `,
})
export class RefBranchesCmp {
  cond = true;
  log(v: any) {}
}

// A local reference used before the element that declares it.
@Component({
  selector: 'ref-before-decl-cmp',
  template: `
    <button (click)="use(tpl)">{{ tpl }}</button>
    <ng-template #tpl>content</ng-template>
  `,
})
export class RefBeforeDeclCmp {
  use(v: any) {}
}
```
