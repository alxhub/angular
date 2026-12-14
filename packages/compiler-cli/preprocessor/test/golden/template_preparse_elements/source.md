# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true
  },
  "files": ["preparse.component.ts"]
}
```

# /preparse.component.ts
```ts
import { Component } from '@angular/core';

@Component({
  selector: 'app-preparse',
  template: `<script>alert(1)</script><style>.from-template { color: red; }</style><link rel="stylesheet" href="./extra.css"><link rel="stylesheet" href="https://example.com/remote.css">
<pre>
line</pre><textarea>
text</textarea><listing>
listed</listing><pre>

two</pre>`,
  styles: ['.from-decorator { color: blue; }'],
  standalone: true,
})
export class PreparseComponent {}

@Component({
  selector: 'app-preparse-nostyles',
  template: `<div><style>.only-template { color: green; }</style>text</div>`,
  standalone: true,
})
export class PreparseNoStylesComponent {}
```

# /extra.css
```css
.from-link { color: purple; }
```
