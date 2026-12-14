# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["connected.component.ts"]
}
```

# /connected.component.ts
```ts
import { Component } from '@angular/core';

@Component({
  selector: 'app-connected',
  template: `
    @if (a) {A} <!-- c --> @else if (b) {B}
    <!-- between -->
    @else {C}
    @for (item of items; track item) {<i>{{ item }}</i>} <!-- c --> @empty {none}
    @defer (on idle) {D} <!-- c --> @placeholder {P} <!-- c --> @loading {L}
  `,
  standalone: true,
})
export class ConnectedComponent {
  a = true;
  b = false;
  items = [1, 2];
}

@Component({
  selector: 'app-connected-preserved',
  template: `@if (a) {A} <!-- c --> @else {B} <span>after</span>`,
  standalone: true,
  preserveWhitespaces: true,
})
export class ConnectedPreservedComponent {
  a = true;
}
```
