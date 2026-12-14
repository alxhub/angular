# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["switch.component.ts"]
}
```

# /switch.component.ts
```ts
import { Component } from '@angular/core';

@Component({
  selector: 'app-switch',
  template: `
    @switch (x) { @default @case (1) {X} @case (2) {Y} }
    @switch (x) { @case (1) @case (2) {A} @case (3) {} <!-- c --> @default {D} }
    @switch (x) { @case (1) {one} @case (2) {two} @default never; }
  `,
  standalone: true,
})
export class SwitchComponent {
  x: 1 | 2 | 3 = 1;
}
```
