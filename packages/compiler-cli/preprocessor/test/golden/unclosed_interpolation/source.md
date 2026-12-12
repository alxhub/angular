# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["unclosed.component.ts"]
}
```

# /unclosed.component.ts
```ts
import { Component } from '@angular/core';

@Component({
  selector: 'app-unclosed',
  template: `
    <p title="{{ a }} and {{ b">{{ a }} and {{ b</p>
    <span class="x {{ c">{{ c</span>
    <i>{{ a }} {{ 'x}}' }} {{ d</i>
  `,
  standalone: true,
})
export class UnclosedComponent {
  a = 1;
  b = 2;
  c = 3;
  d = 4;
}
```
