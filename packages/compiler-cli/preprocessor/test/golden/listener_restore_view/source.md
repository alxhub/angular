# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["restore.ts"]
}
```

# /restore.ts
```ts
import { Component } from '@angular/core';

// Listeners restore their view (`ɵɵrestoreView`) when the view may need it: always in embedded
// views, and in the root view when it declares a local reference or `@let`. A handler that turns
// out to be just `restoreView(); return resetView(expr)` is reduced to `return expr`.
@Component({
  selector: 'root-ref-cmp',
  template: `
    <input #field (click)="onClick()" [(ngModelLike)]="value" (keyup)="first($event); second()" />
  `,
})
export class RootRefCmp {
  value = '';
  onClick() {}
  first(e: Event) {}
  second() {}
}

@Component({
  selector: 'root-let-cmp',
  template: `
    @let total = 1 + 2;
    <button (click)="onClick()" (dblclick)="first($event); second()">{{ total }}</button>
  `,
})
export class RootLetCmp {
  onClick() {}
  first(e: Event) {}
  second() {}
}

@Component({
  selector: 'no-scope-cmp',
  template: `<button (click)="first($event); second()"></button>`,
})
export class NoScopeCmp {
  first(e: Event) {}
  second() {}
}

@Component({
  selector: 'embedded-cmp',
  template: `
    @if (show) {
      <button (click)="$event.preventDefault()" (dblclick)="$event.preventDefault(); $event.stopPropagation()"></button>
    }
  `,
})
export class EmbeddedCmp {
  show = true;
}
```
