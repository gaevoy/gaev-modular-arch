# Java Modular Architecture Demo

A demonstration of the **[Dependency Inversion Principle](https://en.wikipedia.org/wiki/Dependency_inversion_principle) applied at the Maven module level** — the same architectural idea as the React version (npm workspaces + barrel bundles) and the .NET version (class library projects + `IServiceCollection`), expressed through a Maven multi-module reactor and Spring's application context.

> **This is a demo project.** The goal is to illustrate architectural principles with minimal noise. Dependencies are kept to the bare minimum intentionally — no tests, no ArchUnit, no JPMS, no Lombok, no MapStruct, no Spring Modulith, no JPA, no Resilience4j, no Micrometer. Spring Boot's built-in container and Spring MVC are sufficient to demonstrate the pattern without introducing libraries whose setup would obscure the architecture itself.

## Overview and Motivation

In a monolithic build it is tempting to let features call each other's classes directly. Over time this creates a tangled graph where everything depends on everything. The pattern shown here enforces a hard boundary:

- **Contract modules** export only interfaces and records. Their `pom.xml` has no `<dependencies>` element at all — not even Spring.
- **Impl modules** contain the concrete logic. They may depend on *their own* contract module and on the contracts of other features — never on another feature's impl.
- **Host** is the only module where contracts are wired to implementations. It knows about everything so that nothing else has to.

The result: you can swap, stub, or extract any feature without touching other features' source code.

## Module Types

| Type | Allowed dependencies | Contains |
|---|---|---|
| `*-contract` | none | interfaces, records |
| `*-impl` | own contract + other contracts + `spring-context`/`spring-webmvc` | service class, controller, `*FeatureConfiguration` |
| `host` | all contracts + all impls | `ModularArchApplication`, Spring Boot starter, Swagger UI |

Rules enforced by Maven dependencies (not by convention or code review):

- An impl module *cannot* reference another impl module — the `pom.xml` simply does not have that `<dependency>`, so the classes are not on its compile classpath.
- Contract modules have no dependencies at all.

Impl modules depend on `spring-context` and `spring-webmvc` rather than on `spring-boot-starter-webmvc`. The starter drags in an embedded Tomcat, which belongs to the host, not to a feature library. This is the deliberate parallel to the .NET version's `<FrameworkReference Include="Microsoft.AspNetCore.App" />`: a feature gets the framework, not a server.

## Dependency Graph

```mermaid
flowchart BT
    HOST["host"]

    subgraph user["User Feature"]
        UC["user-contract"]
        UI["user-impl"]
    end

    subgraph dashboard["Dashboard Feature"]
        DC["dashboard-contract"]
        DI["dashboard-impl"]
    end

    subgraph currency["Currency Feature"]
        CC["currency-contract"]
        CI["currency-impl"]
    end

    UI --> UC
    CI --> CC
    DI --> DC
    DI --> UC
    DI --> CC

    HOST --> UI
    HOST --> CI
    HOST --> DI

    classDef contracts fill:#1a3a5c,stroke:#5b9bd5,color:#cce5ff
    classDef impl fill:#2a3a1a,stroke:#7daf3d,color:#d5f0b0
    classDef host fill:#3a1a1a,stroke:#d54b4b,color:#ffd5d5

    class UC,CC,DC contracts
    class UI,CI,DI impl
    class HOST host

    style user fill:none,stroke:#888,stroke-dasharray:5 5
    style currency fill:none,stroke:#888,stroke-dasharray:5 5
    style dashboard fill:none,stroke:#888,stroke-dasharray:5 5
```

**Legend:** blue — contract (interfaces & records) &nbsp;·&nbsp; green — impl (service classes) &nbsp;·&nbsp; red — host (wiring only)

## The `*FeatureConfiguration` Convention

Each impl module exposes exactly one **public** class: a `@Configuration` that declares the feature's beans — the service and its controller. This mirrors `RegistrationExtensions` in the .NET version and `register.ts` in the React version.

```java
// user-impl/…/user/impl/UserFeatureConfiguration.java
@Configuration(proxyBeanMethods = false)
public class UserFeatureConfiguration {

    @Bean
    UserService userService() {
        return new InMemoryUserService();
    }

    @Bean
    UserController userController(UserService userService) {
        return new UserController(userService);
    }
}
```

The host imports all three in one place:

```java
@SpringBootApplication
@Import({
        UserFeatureConfiguration.class,
        CurrencyFeatureConfiguration.class,
        DashboardFeatureConfiguration.class
})
public class ModularArchApplication {
    public static void main(String[] args) {
        SpringApplication.run(ModularArchApplication.class, args);
    }
}
```

The host orchestrates — it does not know which concrete class backs each interface. `UserService userService()` returns the interface type; `InMemoryUserService` is package-private and invisible from here.

> **Why not component scan or auto-configuration?** Both would work, and Spring Boot starters normally use `AutoConfiguration.imports` so a module registers itself just by being on the classpath. That is convenient, but it makes the wiring implicit: nothing in the codebase would name the set of enabled features. The explicit `@Import` keeps the host as the single, greppable wiring point — which is the property this demo exists to show.

> **Why is the host in `com.gaev.modulararch.host` and not `com.gaev.modulararch`?** `@SpringBootApplication` implies `@ComponentScan` of its own package and everything below it. If the host sat in the parent package it would sweep in every feature's `@RestController` and `@Configuration` automatically, and the `@Import` above would become decoration. Features live in sibling packages precisely so that the only way in is the explicit import.

## Package-Private Implementations

Inside an impl module, everything except the `@Configuration` is **package-private and `final`**:

```java
final class InMemoryUserService implements UserService { … }   // no 'public'

@RestController
@RequestMapping("/users")
final class UserController { … }                               // no 'public'
```

This is the Java counterpart of the .NET version's `internal sealed class`. Outside the package the concrete type is invisible; the only way to obtain an instance is through the interface via the container. Spring registers and invokes package-private beans without complaint — it calls `ReflectionUtils.makeAccessible` on handler methods.

In production you might make them `public` to allow direct instantiation in unit tests, or keep them package-private and put the tests in the same package (the usual Java answer, since `src/test/java` mirrors the main package structure).

## Cross-Feature Injection (Dashboard Example)

`DefaultDashboardService` lives in `dashboard-impl`. Its constructor takes `UserService` and `CurrencyService` — both interfaces from contract modules:

```java
final class DefaultDashboardService implements DashboardService {

    private final UserService users;
    private final CurrencyService currency;

    DefaultDashboardService(UserService users, CurrencyService currency) { … }
}
```

Spring resolves the concrete `InMemoryUserService` and `FixedRateCurrencyService` and injects them. `dashboard-impl` never imports `user-impl` or `currency-impl` — and could not, because `dashboard-impl/pom.xml` only lists the three contracts:

```xml
<dependency><artifactId>dashboard-contract</artifactId>…</dependency>
<dependency><artifactId>user-contract</artifactId>…</dependency>
<dependency><artifactId>currency-contract</artifactId>…</dependency>
```

Adding `user-impl` there is the one edit that would break the architecture, which is exactly why the rule is visible in a single reviewable file rather than spread across import statements.

## Features

Each feature lives in its own subfolder under `features/` — that folder is the feature boundary. Ownership is tangible (one folder = one owner), discoverability is straightforward (no guessing where a feature's docs live), and future additions (tests, ADRs, architecture diagrams, `CLAUDE.md`) have a natural home without a per-file naming decision.

| Feature | Description |
|---|---|
| [User](features/user/README.md) | User management — create and look up users |
| [Currency](features/currency/README.md) | Currency conversion |
| [Dashboard](features/dashboard/README.md) | Cross-feature summary (user count + sample conversion) |

## How to Add a New Feature

1. Create `features/myfeature/myfeature-contract/pom.xml` — parent `modular-arch-parent`, artifactId `myfeature-contract`, **no `<dependencies>`**.
2. Add the interface and records under `src/main/java/com/gaev/modulararch/myfeature/contract/`.
3. Create `features/myfeature/myfeature-impl/pom.xml` — depend on `myfeature-contract`, on any *other feature's contract* you need (never an impl), plus `spring-context` and `spring-webmvc`.
4. Implement the interface as a package-private `final class` (see note above).
5. Add a package-private `@RestController` for the feature's endpoints.
6. Add the one public class, `MyFeatureConfiguration`, with a `@Bean` per service and controller.
7. Register both modules in `java/pom.xml` under `<modules>`.
8. In `host/pom.xml`: add dependencies on `myfeature-contract` and `myfeature-impl`.
9. In `ModularArchApplication`: add `MyFeatureConfiguration.class` to `@Import`.

No other module changes.

## Getting Started

```bash
cd java
./mvnw package                                    # build all 7 modules
java -jar host/target/host-1.0.0-SNAPSHOT.jar     # run
```

Maven itself is not required — `./mvnw` downloads the pinned version (3.9.16) on first run. Requires JDK 17 or newer; the build targets Java 26, which Spring Boot 4.1 supports.

For the development loop with restart-on-change:

```bash
./mvnw install                     # publish the modules to your local repo once
./mvnw -pl host spring-boot:run
```

The app starts on `http://localhost:8080`. Open `http://localhost:8080/swagger-ui.html` for the Swagger UI, or `http://localhost:8080/v3/api-docs` for the raw OpenAPI document.

### Available Endpoints

| Method | Path | Description |
|---|---|---|
| GET | `/users` | List all users |
| GET | `/users/{id}` | Get a user by UUID |
| POST | `/users` | Create a user `{"name":"…","email":"…"}` |
| GET | `/currency/convert?amount=100&from=USD&to=EUR` | Convert currency |
| GET | `/dashboard` | Cross-feature summary (user count + sample conversion) |

### Checking the Boundaries Hold

```bash
# dashboard-impl resolves contracts only — no impl module in its tree
./mvnw -q dependency:tree -pl features/dashboard/dashboard-impl | grep com.gaev

# no impl module imports another feature's impl package
grep -rn "^import com\.gaev\.modulararch\..*\.impl\." features/*/*-impl/src/main/java

# only *FeatureConfiguration is public inside an impl module
grep -rn "^public " features/*/*-impl/src/main/java
```
