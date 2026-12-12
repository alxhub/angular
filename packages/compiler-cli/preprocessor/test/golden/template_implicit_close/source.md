# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["implicit.component.ts"]
}
```

# /implicit.component.ts
```ts
import { Component } from '@angular/core';

@Component({
  selector: 'app-implicit',
  template: `
    <dl><dt>term<dd>def<dt>term2<dd>def2</dl>
    <ruby>a<rb>b<rt>c<rtc>d<rp>(<rt>e</ruby>
    <select><optgroup label="a"><option>1<optgroup label="b"><option>2</select>
    <p>para<div>block</div>
  `,
  standalone: true,
})
export class ImplicitComponent {}
```
