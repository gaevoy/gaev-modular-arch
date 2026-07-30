package com.gaev.modulararch.host;

import com.gaev.modulararch.currency.impl.CurrencyFeatureConfiguration;
import com.gaev.modulararch.dashboard.impl.DashboardFeatureConfiguration;
import com.gaev.modulararch.user.impl.UserFeatureConfiguration;
import org.springframework.boot.SpringApplication;
import org.springframework.boot.autoconfigure.SpringBootApplication;
import org.springframework.context.annotation.Import;

/**
 * The only place that knows every feature.
 *
 * <p>Note the package: {@code com.gaev.modulararch.host}, not {@code com.gaev.modulararch}.
 * {@code @SpringBootApplication} component-scans its own package downward, so sitting in the parent
 * package would silently pick up every feature's classes and the explicit wiring below would become
 * decoration. Features live in sibling packages and are registered only by the {@code @Import}.
 */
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
