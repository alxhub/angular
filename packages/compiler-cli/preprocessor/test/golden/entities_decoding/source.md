# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["entities.component.ts"]
}
```

# /entities.component.ts
```ts
import { Component } from '@angular/core';

@Component({
  selector: 'app-entities',
  template: `
    <p>{{ a &lt; b }}</p>
    <p>{{ x ? '&nbsp;' : '' }}|{{ y &amp;&amp; z }}</p>
    <p>&copy; &hellip; &frac12; &CounterClockwiseContourIntegral; &#x1F600; &#169; &NotEqualTilde;</p>
    <p>a & b &unknownish c; &amp d</p>
    <p title="&laquo;{{ name }}&raquo;" [attr.aria-label]="label + '&rarr;'">{{ '&gt;' }}</p>
    <textarea>x &lt; y</textarea>
  `,
  standalone: true,
})
export class EntitiesComponent {
  a = 1;
  b = 2;
  x = true;
  y = true;
  z = 'z';
  name = 'n';
  label = 'l';
}
```
