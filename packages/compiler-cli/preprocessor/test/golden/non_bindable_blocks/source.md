# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["nonbindable.component.ts"]
}
```

# /nonbindable.component.ts
```ts
import { Component } from '@angular/core';

@Component({
  selector: 'app-non-bindable',
  template: `<div ngNonBindable>@if (a) {x {{ y }}} @else {z}<span ngNonBindable title="{{ t }}">s</span>@let v =  a + 1 ;@for (i of l; track i) {<b>{{ i }}</b>}@switch (a) { @case (1) {c} }{a, select, x {X} other {O}}<!-- c --><script>bad()</script><style>.x{}</style></div>`,
  standalone: true,
})
export class NonBindableComponent {
  a = 1;
  y = 2;
  t = 3;
  l = [1];
}
```
