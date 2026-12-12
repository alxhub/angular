# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["params.component.ts"]
}
```

# /params.component.ts
```ts
import { Component } from '@angular/core';

@Component({
  selector: 'app-params',
  template: `
    @if (s === ';') {semi}
    @if (s === 'a)b'; as value) {{{ value }}}
    @for (item
    of items; track item.id; let i = $index, last = $last) {{{ i }}{{ last }}{{ item.id }}}
    @for ((entry of entries);track entry) {{{ entry }}}
    @switch (s) { @case (';') {semi} @default {other} }
  `,
  standalone: true,
})
export class ParamsComponent {
  s = ';';
  items = [{ id: 1 }];
  entries = ['x'];
}
```
