# /angular.json
```json
{
  // An Angular CLI workspace: `ngp angular.json` compiles the build target tsconfig of the
  // project whose root contains `angular.json` (the application, rooted at the workspace), and
  // `ngp projects/lib/src` that of the project with the most specific root containing it (the
  // library), both with the workspace's directory as the root.
  "version": 1,
  "projects": {
    "lib": {
      "root": "projects/lib",
      "projectType": "library",
      "architect": {
        "build": {
          "options": {"tsConfig": "projects/lib/tsconfig.lib.json"}
        }
      }
    },
    "app": {
      "root": "",
      "projectType": "application",
      "architect": {
        "build": {
          "options": {
            "browser": "src/main.ts",
            "tsConfig": "tsconfig.json"
          }
        }
      }
    }
  }
}
```

# /tsconfig.json
```json
{
  "compilerOptions": {
    "strict": true,
    "target": "ES2022",
    "module": "ES2022",
    "moduleResolution": "node"
  },
  "files": ["src/app.component.ts"]
}
```

# /src/app.component.ts
```ts
import { Component } from '@angular/core';

@Component({
  selector: 'app-root',
  templateUrl: './app.component.html',
  styleUrls: ['./app.component.css'],
})
export class AppComponent {
  title = 'app';
}
```

# /src/app.component.html
```html
<h1>{{ title }}</h1>
```

# /src/app.component.css
```css
h1 { color: blue; }
```

# /projects/lib/tsconfig.lib.json
```json
{
  "extends": "../../tsconfig.json",
  "files": ["src/lib.component.ts"]
}
```

# /projects/lib/src/lib.component.ts
```ts
import { Component } from '@angular/core';

@Component({
  selector: 'lib-root',
  template: '<p>{{ name }}</p>',
})
export class LibComponent {
  name = 'lib';
}
```
