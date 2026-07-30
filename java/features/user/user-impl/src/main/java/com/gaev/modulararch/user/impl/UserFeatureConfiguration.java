package com.gaev.modulararch.user.impl;

import com.gaev.modulararch.user.contract.UserService;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;

/**
 * The one public class in this module — the User feature's registration surface.
 *
 * <p>The host {@code @Import}s it; nothing else in the application can reach
 * {@code InMemoryUserService} or {@code UserController}, which are package-private.
 */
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
