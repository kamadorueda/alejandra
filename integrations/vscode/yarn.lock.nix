{ fetchurl, fetchgit, linkFarm, runCommand, gnutar }: rec {
  offline_cache = linkFarm "offline" packages;
  packages = [
    {
      name = "_azure_abort_controller___abort_controller_2.2.0.tgz";
      path = fetchurl {
        name = "_azure_abort_controller___abort_controller_2.2.0.tgz";
        url  = "https://registry.yarnpkg.com/@azure/abort-controller/-/abort-controller-2.2.0.tgz";
        sha512 = "fNAjWnA/nZ2jz31kxR/AqRaUT8ewHBw/WuBIosK0moMy1C9e5ValbDfFdIxJzVOOYaYkV/b2F1S4H/aHiqfVQg==";
      };
    }
    {
      name = "_azure_core_auth___core_auth_1.11.0.tgz";
      path = fetchurl {
        name = "_azure_core_auth___core_auth_1.11.0.tgz";
        url  = "https://registry.yarnpkg.com/@azure/core-auth/-/core-auth-1.11.0.tgz";
        sha512 = "IUZydyTUkDnYdstOW9pFOOUQlBjAepK5teihDE3x6yxsPJs/hsAaaYpeGxdxrgtOiJbBKSjKW7MDk7AEhb4LRg==";
      };
    }
    {
      name = "_azure_core_client___core_client_1.11.2.tgz";
      path = fetchurl {
        name = "_azure_core_client___core_client_1.11.2.tgz";
        url  = "https://registry.yarnpkg.com/@azure/core-client/-/core-client-1.11.2.tgz";
        sha512 = "ajuIU1aMoTs/ERYrKnIqQrV5Vz3RL8mwDC5RdedIXUvR7pi6cWzeYmt0LfNz6+W91CuCO4WJG0zA6+PhU1X+hw==";
      };
    }
    {
      name = "_azure_core_process___core_process_1.0.0.tgz";
      path = fetchurl {
        name = "_azure_core_process___core_process_1.0.0.tgz";
        url  = "https://registry.yarnpkg.com/@azure/core-process/-/core-process-1.0.0.tgz";
        sha512 = "/shnJ+ooO8WPxDhPEeI/2oRQuubn16gZ6CvlbpWbEswZfzwI9tI/sMAHmF3x1LuQ9yZYXfLW3TjzGMLEC5blKg==";
      };
    }
    {
      name = "_azure_core_rest_pipeline___core_rest_pipeline_1.25.1.tgz";
      path = fetchurl {
        name = "_azure_core_rest_pipeline___core_rest_pipeline_1.25.1.tgz";
        url  = "https://registry.yarnpkg.com/@azure/core-rest-pipeline/-/core-rest-pipeline-1.25.1.tgz";
        sha512 = "fTIA3CAm/cdODqiXkO6jYOIkU2Ylld7vq65KGc70gTwl12sLQsC8v7I5t6tp2N2CfUONzZBXyeFw7KEu6Ks2zg==";
      };
    }
    {
      name = "_azure_core_tracing___core_tracing_1.4.0.tgz";
      path = fetchurl {
        name = "_azure_core_tracing___core_tracing_1.4.0.tgz";
        url  = "https://registry.yarnpkg.com/@azure/core-tracing/-/core-tracing-1.4.0.tgz";
        sha512 = "eGwxD0AtncrxeBM4tG8R55Pc3rdX1hNW2WibJAgYpCVA6E93mvvVH+LcssoVjOBrSKWS55yEIHsk0X8ctHmfOQ==";
      };
    }
    {
      name = "_azure_core_util___core_util_1.14.0.tgz";
      path = fetchurl {
        name = "_azure_core_util___core_util_1.14.0.tgz";
        url  = "https://registry.yarnpkg.com/@azure/core-util/-/core-util-1.14.0.tgz";
        sha512 = "9n2pWK61veAuN0V20t9lOuoV4CFMdyAZ1ygZzvBGk/pBBJRib/PjL9PLXa/aI2CcPpyHfqVsxxqLCYl6uZlfDw==";
      };
    }
    {
      name = "_azure_identity___identity_4.14.1.tgz";
      path = fetchurl {
        name = "_azure_identity___identity_4.14.1.tgz";
        url  = "https://registry.yarnpkg.com/@azure/identity/-/identity-4.14.1.tgz";
        sha512 = "HHuuFrmN1uuF9D5A6aAo5eHzNFNX4Q+P4SksZqDKse5YaJFFy/zDLG3wXHEV2FVGgetZ3QM8jGURNBtnQYf1NQ==";
      };
    }
    {
      name = "_azure_logger___logger_1.4.0.tgz";
      path = fetchurl {
        name = "_azure_logger___logger_1.4.0.tgz";
        url  = "https://registry.yarnpkg.com/@azure/logger/-/logger-1.4.0.tgz";
        sha512 = "rbAE25KUfjU/s3XHUdJgceoCP5dEOpMx85J04kF+QMdta73XkuG9JGHHinch+XIoKpBdqljin+KqURpJriSzLA==";
      };
    }
    {
      name = "_azure_msal_browser___msal_browser_5.31.1.tgz";
      path = fetchurl {
        name = "_azure_msal_browser___msal_browser_5.31.1.tgz";
        url  = "https://registry.yarnpkg.com/@azure/msal-browser/-/msal-browser-5.31.1.tgz";
        sha512 = "DUthLEckBls+DlmJ0gHGJCNx/DH6uPup81v6l9jH1DIz8KPiMuPXfA4Ri4hGel7bwqkvHQW1Ln0vJqfZOQdmbQ==";
      };
    }
    {
      name = "_azure_msal_common___msal_common_16.18.0.tgz";
      path = fetchurl {
        name = "_azure_msal_common___msal_common_16.18.0.tgz";
        url  = "https://registry.yarnpkg.com/@azure/msal-common/-/msal-common-16.18.0.tgz";
        sha512 = "s8KSGftv9kpQDD4RpOPTdsyK3SjSIKdCNDfAjeWOQAKi/EkNZ0Bk9ePZS+rUdYXXSSuQH5n992+zOZFP60W+uw==";
      };
    }
    {
      name = "_azure_msal_node___msal_node_7.2.4.tgz";
      path = fetchurl {
        name = "_azure_msal_node___msal_node_7.2.4.tgz";
        url  = "https://registry.yarnpkg.com/@azure/msal-node/-/msal-node-7.2.4.tgz";
        sha512 = "zJxXVdSuWgog5ZVKGfS/OqZqKGkNu/N55xHlyGYvwJzjgWJWqCg0zy9meOCa7CFG1npTGdX4bvtNS/zZ7tQdzg==";
      };
    }
    {
      name = "_inquirer_ansi___ansi_1.0.2.tgz";
      path = fetchurl {
        name = "_inquirer_ansi___ansi_1.0.2.tgz";
        url  = "https://registry.yarnpkg.com/@inquirer/ansi/-/ansi-1.0.2.tgz";
        sha512 = "S8qNSZiYzFd0wAcyG5AXCvUHC5Sr7xpZ9wZ2py9XR88jUz8wooStVx5M6dRzczbBWjic9NP7+rY0Xi7qqK/aMQ==";
      };
    }
    {
      name = "_inquirer_checkbox___checkbox_4.3.2.tgz";
      path = fetchurl {
        name = "_inquirer_checkbox___checkbox_4.3.2.tgz";
        url  = "https://registry.yarnpkg.com/@inquirer/checkbox/-/checkbox-4.3.2.tgz";
        sha512 = "VXukHf0RR1doGe6Sm4F0Em7SWYLTHSsbGfJdS9Ja2bX5/D5uwVOEjr07cncLROdBvmnvCATYEWlHqYmXv2IlQA==";
      };
    }
    {
      name = "_inquirer_confirm___confirm_5.1.21.tgz";
      path = fetchurl {
        name = "_inquirer_confirm___confirm_5.1.21.tgz";
        url  = "https://registry.yarnpkg.com/@inquirer/confirm/-/confirm-5.1.21.tgz";
        sha512 = "KR8edRkIsUayMXV+o3Gv+q4jlhENF9nMYUZs9PA2HzrXeHI8M5uDag70U7RJn9yyiMZSbtF5/UexBtAVtZGSbQ==";
      };
    }
    {
      name = "_inquirer_core___core_10.3.2.tgz";
      path = fetchurl {
        name = "_inquirer_core___core_10.3.2.tgz";
        url  = "https://registry.yarnpkg.com/@inquirer/core/-/core-10.3.2.tgz";
        sha512 = "43RTuEbfP8MbKzedNqBrlhhNKVwoK//vUFNW3Q3vZ88BLcrs4kYpGg+B2mm5p2K/HfygoCxuKwJJiv8PbGmE0A==";
      };
    }
    {
      name = "_inquirer_editor___editor_4.2.23.tgz";
      path = fetchurl {
        name = "_inquirer_editor___editor_4.2.23.tgz";
        url  = "https://registry.yarnpkg.com/@inquirer/editor/-/editor-4.2.23.tgz";
        sha512 = "aLSROkEwirotxZ1pBaP8tugXRFCxW94gwrQLxXfrZsKkfjOYC1aRvAZuhpJOb5cu4IBTJdsCigUlf2iCOu4ZDQ==";
      };
    }
    {
      name = "_inquirer_expand___expand_4.0.23.tgz";
      path = fetchurl {
        name = "_inquirer_expand___expand_4.0.23.tgz";
        url  = "https://registry.yarnpkg.com/@inquirer/expand/-/expand-4.0.23.tgz";
        sha512 = "nRzdOyFYnpeYTTR2qFwEVmIWypzdAx/sIkCMeTNTcflFOovfqUk+HcFhQQVBftAh9gmGrpFj6QcGEqrDMDOiew==";
      };
    }
    {
      name = "_inquirer_external_editor___external_editor_1.0.3.tgz";
      path = fetchurl {
        name = "_inquirer_external_editor___external_editor_1.0.3.tgz";
        url  = "https://registry.yarnpkg.com/@inquirer/external-editor/-/external-editor-1.0.3.tgz";
        sha512 = "RWbSrDiYmO4LbejWY7ttpxczuwQyZLBUyygsA9Nsv95hpzUWwnNTVQmAq3xuh7vNwCp07UTmE5i11XAEExx4RA==";
      };
    }
    {
      name = "_inquirer_figures___figures_1.0.15.tgz";
      path = fetchurl {
        name = "_inquirer_figures___figures_1.0.15.tgz";
        url  = "https://registry.yarnpkg.com/@inquirer/figures/-/figures-1.0.15.tgz";
        sha512 = "t2IEY+unGHOzAaVM5Xx6DEWKeXlDDcNPeDyUpsRc6CUhBfU3VQOEl+Vssh7VNp1dR8MdUJBWhuObjXCsVpjN5g==";
      };
    }
    {
      name = "_inquirer_input___input_4.3.1.tgz";
      path = fetchurl {
        name = "_inquirer_input___input_4.3.1.tgz";
        url  = "https://registry.yarnpkg.com/@inquirer/input/-/input-4.3.1.tgz";
        sha512 = "kN0pAM4yPrLjJ1XJBjDxyfDduXOuQHrBB8aLDMueuwUGn+vNpF7Gq7TvyVxx8u4SHlFFj4trmj+a2cbpG4Jn1g==";
      };
    }
    {
      name = "_inquirer_number___number_3.0.23.tgz";
      path = fetchurl {
        name = "_inquirer_number___number_3.0.23.tgz";
        url  = "https://registry.yarnpkg.com/@inquirer/number/-/number-3.0.23.tgz";
        sha512 = "5Smv0OK7K0KUzUfYUXDXQc9jrf8OHo4ktlEayFlelCjwMXz0299Y8OrI+lj7i4gCBY15UObk76q0QtxjzFcFcg==";
      };
    }
    {
      name = "_inquirer_password___password_4.0.23.tgz";
      path = fetchurl {
        name = "_inquirer_password___password_4.0.23.tgz";
        url  = "https://registry.yarnpkg.com/@inquirer/password/-/password-4.0.23.tgz";
        sha512 = "zREJHjhT5vJBMZX/IUbyI9zVtVfOLiTO66MrF/3GFZYZ7T4YILW5MSkEYHceSii/KtRk+4i3RE7E1CUXA2jHcA==";
      };
    }
    {
      name = "_inquirer_prompts___prompts_7.10.1.tgz";
      path = fetchurl {
        name = "_inquirer_prompts___prompts_7.10.1.tgz";
        url  = "https://registry.yarnpkg.com/@inquirer/prompts/-/prompts-7.10.1.tgz";
        sha512 = "Dx/y9bCQcXLI5ooQ5KyvA4FTgeo2jYj/7plWfV5Ak5wDPKQZgudKez2ixyfz7tKXzcJciTxqLeK7R9HItwiByg==";
      };
    }
    {
      name = "_inquirer_rawlist___rawlist_4.1.11.tgz";
      path = fetchurl {
        name = "_inquirer_rawlist___rawlist_4.1.11.tgz";
        url  = "https://registry.yarnpkg.com/@inquirer/rawlist/-/rawlist-4.1.11.tgz";
        sha512 = "+LLQB8XGr3I5LZN/GuAHo+GpDJegQwuPARLChlMICNdwW7OwV2izlCSCxN6cqpL0sMXmbKbFcItJgdQq5EBXTw==";
      };
    }
    {
      name = "_inquirer_search___search_3.2.2.tgz";
      path = fetchurl {
        name = "_inquirer_search___search_3.2.2.tgz";
        url  = "https://registry.yarnpkg.com/@inquirer/search/-/search-3.2.2.tgz";
        sha512 = "p2bvRfENXCZdWF/U2BXvnSI9h+tuA8iNqtUKb9UWbmLYCRQxd8WkvwWvYn+3NgYaNwdUkHytJMGG4MMLucI1kA==";
      };
    }
    {
      name = "_inquirer_select___select_4.4.2.tgz";
      path = fetchurl {
        name = "_inquirer_select___select_4.4.2.tgz";
        url  = "https://registry.yarnpkg.com/@inquirer/select/-/select-4.4.2.tgz";
        sha512 = "l4xMuJo55MAe+N7Qr4rX90vypFwCajSakx59qe/tMaC1aEHWLyw68wF4o0A4SLAY4E0nd+Vt+EyskeDIqu1M6w==";
      };
    }
    {
      name = "_inquirer_type___type_3.0.10.tgz";
      path = fetchurl {
        name = "_inquirer_type___type_3.0.10.tgz";
        url  = "https://registry.yarnpkg.com/@inquirer/type/-/type-3.0.10.tgz";
        sha512 = "BvziSRxfz5Ov8ch0z/n3oijRSEcEsHnhggm4xFZe93DHcUCTlutlq9Ox4SVENAfcRD22UQq7T/atg9Wr3k09eA==";
      };
    }
    {
      name = "_napi_rs_keyring_darwin_arm64___keyring_darwin_arm64_1.3.0.tgz";
      path = fetchurl {
        name = "_napi_rs_keyring_darwin_arm64___keyring_darwin_arm64_1.3.0.tgz";
        url  = "https://registry.yarnpkg.com/@napi-rs/keyring-darwin-arm64/-/keyring-darwin-arm64-1.3.0.tgz";
        sha512 = "pl76hJvdYUBn6I24bXiOBMA9nbDapo3I5B+f3OorjDU4dUMSypXeKbOVehJe8fhgTiH24flMyTS3aAIy43xegQ==";
      };
    }
    {
      name = "_napi_rs_keyring_darwin_x64___keyring_darwin_x64_1.3.0.tgz";
      path = fetchurl {
        name = "_napi_rs_keyring_darwin_x64___keyring_darwin_x64_1.3.0.tgz";
        url  = "https://registry.yarnpkg.com/@napi-rs/keyring-darwin-x64/-/keyring-darwin-x64-1.3.0.tgz";
        sha512 = "YcJtEV5LA3cvA4z3BurgxH5IhTsW1JfIvcAAcqcecwk06Si9F9NqkxbZVIfDwQ8oRHgaBmT3zZJnLAotCrVahw==";
      };
    }
    {
      name = "_napi_rs_keyring_freebsd_x64___keyring_freebsd_x64_1.3.0.tgz";
      path = fetchurl {
        name = "_napi_rs_keyring_freebsd_x64___keyring_freebsd_x64_1.3.0.tgz";
        url  = "https://registry.yarnpkg.com/@napi-rs/keyring-freebsd-x64/-/keyring-freebsd-x64-1.3.0.tgz";
        sha512 = "vlLf31TGhfRAaxLDBhg8b89ss0HHD/lyNmL5F3UjSaz5CUXElsJmKYq9fqA/B+cZKUEUcLHHGhF0I/CqcFdaVw==";
      };
    }
    {
      name = "_napi_rs_keyring_linux_arm_gnueabihf___keyring_linux_arm_gnueabihf_1.3.0.tgz";
      path = fetchurl {
        name = "_napi_rs_keyring_linux_arm_gnueabihf___keyring_linux_arm_gnueabihf_1.3.0.tgz";
        url  = "https://registry.yarnpkg.com/@napi-rs/keyring-linux-arm-gnueabihf/-/keyring-linux-arm-gnueabihf-1.3.0.tgz";
        sha512 = "KiWdMMu/Inz/bHHIAGrnF7r54FZDYXuHO6UFF/rhIrshUsxbMG1Rl9lEymNtqqsVo927G0VYcb02FzWQ3iBQRQ==";
      };
    }
    {
      name = "_napi_rs_keyring_linux_arm64_gnu___keyring_linux_arm64_gnu_1.3.0.tgz";
      path = fetchurl {
        name = "_napi_rs_keyring_linux_arm64_gnu___keyring_linux_arm64_gnu_1.3.0.tgz";
        url  = "https://registry.yarnpkg.com/@napi-rs/keyring-linux-arm64-gnu/-/keyring-linux-arm64-gnu-1.3.0.tgz";
        sha512 = "eyKGpY40lm9Jvs1aD294XRH4y7+TlJM0YVAryZeXA6TX0mb4gMkxVXwSQv7MCwgah7raeUd0dKUb4BPAYIgcMg==";
      };
    }
    {
      name = "_napi_rs_keyring_linux_arm64_musl___keyring_linux_arm64_musl_1.3.0.tgz";
      path = fetchurl {
        name = "_napi_rs_keyring_linux_arm64_musl___keyring_linux_arm64_musl_1.3.0.tgz";
        url  = "https://registry.yarnpkg.com/@napi-rs/keyring-linux-arm64-musl/-/keyring-linux-arm64-musl-1.3.0.tgz";
        sha512 = "iIK6JWHXAJqDrEyLY3TmswwloVyt2vj+04TZnew+uSJ9gnDO8EwRbp3/iw3LpWaXiDO7VomGO6y8I0Id8uBZSw==";
      };
    }
    {
      name = "_napi_rs_keyring_linux_riscv64_gnu___keyring_linux_riscv64_gnu_1.3.0.tgz";
      path = fetchurl {
        name = "_napi_rs_keyring_linux_riscv64_gnu___keyring_linux_riscv64_gnu_1.3.0.tgz";
        url  = "https://registry.yarnpkg.com/@napi-rs/keyring-linux-riscv64-gnu/-/keyring-linux-riscv64-gnu-1.3.0.tgz";
        sha512 = "/PGqrwn6EwgtK6vccASSXJRfOSP4vN1F4ASsIQ+7MdrK6hNvAJ1FZPrIuD5gGGdxezo3F++To2Wq7DbuGIeuNQ==";
      };
    }
    {
      name = "_napi_rs_keyring_linux_x64_gnu___keyring_linux_x64_gnu_1.3.0.tgz";
      path = fetchurl {
        name = "_napi_rs_keyring_linux_x64_gnu___keyring_linux_x64_gnu_1.3.0.tgz";
        url  = "https://registry.yarnpkg.com/@napi-rs/keyring-linux-x64-gnu/-/keyring-linux-x64-gnu-1.3.0.tgz";
        sha512 = "2PDK1WKWTu9lBGq9VvNEkSlQD3O7YwVpmnyN2M3cy4v7NJ/8gDMd9GXv3G+FVXN13uhp4gnnPBS+ScefmEeD2A==";
      };
    }
    {
      name = "_napi_rs_keyring_linux_x64_musl___keyring_linux_x64_musl_1.3.0.tgz";
      path = fetchurl {
        name = "_napi_rs_keyring_linux_x64_musl___keyring_linux_x64_musl_1.3.0.tgz";
        url  = "https://registry.yarnpkg.com/@napi-rs/keyring-linux-x64-musl/-/keyring-linux-x64-musl-1.3.0.tgz";
        sha512 = "oJ2HkX8YUo46QBkn0pG+HuIKQNqr523q6vBobCn+P95s4C4K6/kLBqHY/1bg5J4ap31DzsznhnFKcfBNBsjCnw==";
      };
    }
    {
      name = "_napi_rs_keyring_win32_arm64_msvc___keyring_win32_arm64_msvc_1.3.0.tgz";
      path = fetchurl {
        name = "_napi_rs_keyring_win32_arm64_msvc___keyring_win32_arm64_msvc_1.3.0.tgz";
        url  = "https://registry.yarnpkg.com/@napi-rs/keyring-win32-arm64-msvc/-/keyring-win32-arm64-msvc-1.3.0.tgz";
        sha512 = "tOd3c/uAaeoE4ycVlmAdSvygz0Zt3zdca6Y7gokBeIbaRDWpjDIUOpU3MvML59XAaqyuKGsVVu0F/DZb1lHPmw==";
      };
    }
    {
      name = "_napi_rs_keyring_win32_ia32_msvc___keyring_win32_ia32_msvc_1.3.0.tgz";
      path = fetchurl {
        name = "_napi_rs_keyring_win32_ia32_msvc___keyring_win32_ia32_msvc_1.3.0.tgz";
        url  = "https://registry.yarnpkg.com/@napi-rs/keyring-win32-ia32-msvc/-/keyring-win32-ia32-msvc-1.3.0.tgz";
        sha512 = "sPSqeAFZMGqP1R++M2JTza7GQJJ/TpCo6JU6Vcd4jnebvOaEDs9b7eipakU1PJdSvhpC2yXMCNRk9gXfrhuwHQ==";
      };
    }
    {
      name = "_napi_rs_keyring_win32_x64_msvc___keyring_win32_x64_msvc_1.3.0.tgz";
      path = fetchurl {
        name = "_napi_rs_keyring_win32_x64_msvc___keyring_win32_x64_msvc_1.3.0.tgz";
        url  = "https://registry.yarnpkg.com/@napi-rs/keyring-win32-x64-msvc/-/keyring-win32-x64-msvc-1.3.0.tgz";
        sha512 = "4DnCWXwDc0HRKwyRlG5y0VhKZW2tNRQfKKfyj6IX/KWfDNyq9hn4n+GL1auyDcOO/v8PwnhmYo2+rOOqCkvvOg==";
      };
    }
    {
      name = "_napi_rs_keyring___keyring_1.3.0.tgz";
      path = fetchurl {
        name = "_napi_rs_keyring___keyring_1.3.0.tgz";
        url  = "https://registry.yarnpkg.com/@napi-rs/keyring/-/keyring-1.3.0.tgz";
        sha512 = "WrOw/bcXm0f9qHkumlT1QlArXSTWqaY9sunsDpOk+yCCorCKMxvWT/a3xko4EYHVdeZoh00yI2TydXn6eyICDA==";
      };
    }
    {
      name = "_node_rs_crc32_android_arm_eabi___crc32_android_arm_eabi_1.10.8.tgz";
      path = fetchurl {
        name = "_node_rs_crc32_android_arm_eabi___crc32_android_arm_eabi_1.10.8.tgz";
        url  = "https://registry.yarnpkg.com/@node-rs/crc32-android-arm-eabi/-/crc32-android-arm-eabi-1.10.8.tgz";
        sha512 = "Ed2P9uQAOlOSveuPKSlmCctcZ73+9VIBTD84F8MjfKU26q33Y0hYlcl9vlzfc9UQX7LLMGEZhOuU1xxYtx49tg==";
      };
    }
    {
      name = "_node_rs_crc32_android_arm64___crc32_android_arm64_1.10.8.tgz";
      path = fetchurl {
        name = "_node_rs_crc32_android_arm64___crc32_android_arm64_1.10.8.tgz";
        url  = "https://registry.yarnpkg.com/@node-rs/crc32-android-arm64/-/crc32-android-arm64-1.10.8.tgz";
        sha512 = "gvEOdU8tkSwK2McdlMeXDoyqtvJFPYShNopJtGaGMNoltN5EzFOsM/7XKF3rk9JLQ9GnZHQrCxur0Cksonow2A==";
      };
    }
    {
      name = "_node_rs_crc32_darwin_arm64___crc32_darwin_arm64_1.10.8.tgz";
      path = fetchurl {
        name = "_node_rs_crc32_darwin_arm64___crc32_darwin_arm64_1.10.8.tgz";
        url  = "https://registry.yarnpkg.com/@node-rs/crc32-darwin-arm64/-/crc32-darwin-arm64-1.10.8.tgz";
        sha512 = "ylDspj/s3i+FCdTGoLZtOBsbR2PvAsI5taJDE5Pl7kDgeKX7IywdAYQtkh2orvTs0RqCjcnIBxrCDI/O/r+z1g==";
      };
    }
    {
      name = "_node_rs_crc32_darwin_x64___crc32_darwin_x64_1.10.8.tgz";
      path = fetchurl {
        name = "_node_rs_crc32_darwin_x64___crc32_darwin_x64_1.10.8.tgz";
        url  = "https://registry.yarnpkg.com/@node-rs/crc32-darwin-x64/-/crc32-darwin-x64-1.10.8.tgz";
        sha512 = "DVTORLWomcx7F0CxQxlfBszAcMh8IkNGx/hgYHQ4iDnuf/uVjhs7l1hoVBghPymdFxP129+I/+b1WoQBbTJzaQ==";
      };
    }
    {
      name = "_node_rs_crc32_freebsd_x64___crc32_freebsd_x64_1.10.8.tgz";
      path = fetchurl {
        name = "_node_rs_crc32_freebsd_x64___crc32_freebsd_x64_1.10.8.tgz";
        url  = "https://registry.yarnpkg.com/@node-rs/crc32-freebsd-x64/-/crc32-freebsd-x64-1.10.8.tgz";
        sha512 = "ZzuW7RS9VFy7zD64YUFI2dK6tJrlAFfe1NBuNx/ouKZ6SK+NHW5F8hxZNrZCkv2XB7QyZk9wZ53oJ20PKylQTw==";
      };
    }
    {
      name = "_node_rs_crc32_linux_arm_gnueabihf___crc32_linux_arm_gnueabihf_1.10.8.tgz";
      path = fetchurl {
        name = "_node_rs_crc32_linux_arm_gnueabihf___crc32_linux_arm_gnueabihf_1.10.8.tgz";
        url  = "https://registry.yarnpkg.com/@node-rs/crc32-linux-arm-gnueabihf/-/crc32-linux-arm-gnueabihf-1.10.8.tgz";
        sha512 = "5/2kW7V4KMV3o37ApvcnF4Pk11luzLnd38kQZowVCw5D/xGlCByEQOODfJHX9pv0C+4hp+8Dosul06RODjPEUw==";
      };
    }
    {
      name = "_node_rs_crc32_linux_arm64_gnu___crc32_linux_arm64_gnu_1.10.8.tgz";
      path = fetchurl {
        name = "_node_rs_crc32_linux_arm64_gnu___crc32_linux_arm64_gnu_1.10.8.tgz";
        url  = "https://registry.yarnpkg.com/@node-rs/crc32-linux-arm64-gnu/-/crc32-linux-arm64-gnu-1.10.8.tgz";
        sha512 = "Vr1P3+WF+RsUVI8CNLiunl1vuzdpgTR1sf9PxgQFr3o//hh2KdqJeU4zZsFVTn+GbGZtqvRoba0wi8nKMzRLeg==";
      };
    }
    {
      name = "_node_rs_crc32_linux_arm64_musl___crc32_linux_arm64_musl_1.10.8.tgz";
      path = fetchurl {
        name = "_node_rs_crc32_linux_arm64_musl___crc32_linux_arm64_musl_1.10.8.tgz";
        url  = "https://registry.yarnpkg.com/@node-rs/crc32-linux-arm64-musl/-/crc32-linux-arm64-musl-1.10.8.tgz";
        sha512 = "eS8YXANJLBqdOzf5jCNVEXiDI4wjXVqQybaJextJJINvHhnhhOXPar8402GMagewOxGxYsy4C69G8rBIzqL4cg==";
      };
    }
    {
      name = "_node_rs_crc32_linux_x64_gnu___crc32_linux_x64_gnu_1.10.8.tgz";
      path = fetchurl {
        name = "_node_rs_crc32_linux_x64_gnu___crc32_linux_x64_gnu_1.10.8.tgz";
        url  = "https://registry.yarnpkg.com/@node-rs/crc32-linux-x64-gnu/-/crc32-linux-x64-gnu-1.10.8.tgz";
        sha512 = "DFd0eV47MAykz4PQDcBSlEvY3CtXqPt2gkBpvPngCpOUoIJgEk9tKtPjEgUwLatMkvsy4fEvAg7gckGickOyEw==";
      };
    }
    {
      name = "_node_rs_crc32_linux_x64_musl___crc32_linux_x64_musl_1.10.8.tgz";
      path = fetchurl {
        name = "_node_rs_crc32_linux_x64_musl___crc32_linux_x64_musl_1.10.8.tgz";
        url  = "https://registry.yarnpkg.com/@node-rs/crc32-linux-x64-musl/-/crc32-linux-x64-musl-1.10.8.tgz";
        sha512 = "U7fP8FjDQuOb61YoT8EoWDIJ9x40ZrCzM6OcAH1wqYiu9Z94U14S+i8KwTC7YorotGtICdYZ/APn1eI8vNne5w==";
      };
    }
    {
      name = "_node_rs_crc32_win32_arm64_msvc___crc32_win32_arm64_msvc_1.10.8.tgz";
      path = fetchurl {
        name = "_node_rs_crc32_win32_arm64_msvc___crc32_win32_arm64_msvc_1.10.8.tgz";
        url  = "https://registry.yarnpkg.com/@node-rs/crc32-win32-arm64-msvc/-/crc32-win32-arm64-msvc-1.10.8.tgz";
        sha512 = "VJezyT9OWnMPnArDR5ok0ARLemiL83LLNYh4MC++oHoLegqzyBllqNlO8fVp2PmczGkn+rfKkZbtG4w3MQ6BbQ==";
      };
    }
    {
      name = "_node_rs_crc32_win32_ia32_msvc___crc32_win32_ia32_msvc_1.10.8.tgz";
      path = fetchurl {
        name = "_node_rs_crc32_win32_ia32_msvc___crc32_win32_ia32_msvc_1.10.8.tgz";
        url  = "https://registry.yarnpkg.com/@node-rs/crc32-win32-ia32-msvc/-/crc32-win32-ia32-msvc-1.10.8.tgz";
        sha512 = "01HooQK7WiG07/vvp0XzRnqSC5cvXvQ1MsQwlH9wwMWZ9qqHRO1j08cSeSt7DM4eALNisfX83bjqqrHzSKI9Iw==";
      };
    }
    {
      name = "_node_rs_crc32_win32_x64_msvc___crc32_win32_x64_msvc_1.10.8.tgz";
      path = fetchurl {
        name = "_node_rs_crc32_win32_x64_msvc___crc32_win32_x64_msvc_1.10.8.tgz";
        url  = "https://registry.yarnpkg.com/@node-rs/crc32-win32-x64-msvc/-/crc32-win32-x64-msvc-1.10.8.tgz";
        sha512 = "4O6G7yme7s98LUGwiqW7q2QqYmWD2IRQvV+q7+S4vjkUWiXUMbP8QEPYP9cF2WEQSdXCkyDEqDW10zeUdniPRA==";
      };
    }
    {
      name = "_node_rs_crc32___crc32_1.10.8.tgz";
      path = fetchurl {
        name = "_node_rs_crc32___crc32_1.10.8.tgz";
        url  = "https://registry.yarnpkg.com/@node-rs/crc32/-/crc32-1.10.8.tgz";
        sha512 = "gOYKFwkojSdWrSmreCcGocRcAXSpRkNZYxv6nscmtddSWBKVGypdMbfLxu5qgmymdaCNApajuwZblYEfs7HswA==";
      };
    }
    {
      name = "_secretlint_core___core_10.2.2.tgz";
      path = fetchurl {
        name = "_secretlint_core___core_10.2.2.tgz";
        url  = "https://registry.yarnpkg.com/@secretlint/core/-/core-10.2.2.tgz";
        sha512 = "6rdwBwLP9+TO3rRjMVW1tX+lQeo5gBbxl1I5F8nh8bgGtKwdlCMhMKsBWzWg1ostxx/tIG7OjZI0/BxsP8bUgw==";
      };
    }
    {
      name = "_secretlint_profiler___profiler_10.2.2.tgz";
      path = fetchurl {
        name = "_secretlint_profiler___profiler_10.2.2.tgz";
        url  = "https://registry.yarnpkg.com/@secretlint/profiler/-/profiler-10.2.2.tgz";
        sha512 = "qm9rWfkh/o8OvzMIfY8a5bCmgIniSpltbVlUVl983zDG1bUuQNd1/5lUEeWx5o/WJ99bXxS7yNI4/KIXfHexig==";
      };
    }
    {
      name = "_secretlint_secretlint_rule_no_dotenv___secretlint_rule_no_dotenv_10.2.2.tgz";
      path = fetchurl {
        name = "_secretlint_secretlint_rule_no_dotenv___secretlint_rule_no_dotenv_10.2.2.tgz";
        url  = "https://registry.yarnpkg.com/@secretlint/secretlint-rule-no-dotenv/-/secretlint-rule-no-dotenv-10.2.2.tgz";
        sha512 = "KJRbIShA9DVc5Va3yArtJ6QDzGjg3PRa1uYp9As4RsyKtKSSZjI64jVca57FZ8gbuk4em0/0Jq+uy6485wxIdg==";
      };
    }
    {
      name = "_secretlint_secretlint_rule_preset_recommend___secretlint_rule_preset_recommend_10.2.2.tgz";
      path = fetchurl {
        name = "_secretlint_secretlint_rule_preset_recommend___secretlint_rule_preset_recommend_10.2.2.tgz";
        url  = "https://registry.yarnpkg.com/@secretlint/secretlint-rule-preset-recommend/-/secretlint-rule-preset-recommend-10.2.2.tgz";
        sha512 = "K3jPqjva8bQndDKJqctnGfwuAxU2n9XNCPtbXVI5JvC7FnQiNg/yWlQPbMUlBXtBoBGFYp08A94m6fvtc9v+zA==";
      };
    }
    {
      name = "_secretlint_source_creator___source_creator_10.2.2.tgz";
      path = fetchurl {
        name = "_secretlint_source_creator___source_creator_10.2.2.tgz";
        url  = "https://registry.yarnpkg.com/@secretlint/source-creator/-/source-creator-10.2.2.tgz";
        sha512 = "h6I87xJfwfUTgQ7irWq7UTdq/Bm1RuQ/fYhA3dtTIAop5BwSFmZyrchph4WcoEvbN460BWKmk4RYSvPElIIvxw==";
      };
    }
    {
      name = "_secretlint_types___types_10.2.2.tgz";
      path = fetchurl {
        name = "_secretlint_types___types_10.2.2.tgz";
        url  = "https://registry.yarnpkg.com/@secretlint/types/-/types-10.2.2.tgz";
        sha512 = "Nqc90v4lWCXyakD6xNyNACBJNJ0tNCwj2WNk/7ivyacYHxiITVgmLUFXTBOeCdy79iz6HtN9Y31uw/jbLrdOAg==";
      };
    }
    {
      name = "_typespec_ts_http_runtime___ts_http_runtime_0.3.11.tgz";
      path = fetchurl {
        name = "_typespec_ts_http_runtime___ts_http_runtime_0.3.11.tgz";
        url  = "https://registry.yarnpkg.com/@typespec/ts-http-runtime/-/ts-http-runtime-0.3.11.tgz";
        sha512 = "KZlacW7zFdcIOAcpNiV5U9fy0Tfgw7xdEc4rVyuUtQS+UR1Sn32PXuAz+AJ70Y0yzTWh62/pEEpFmWUJl6YySw==";
      };
    }
    {
      name = "_vscode_vsce_sign_alpine_arm64___vsce_sign_alpine_arm64_2.0.8.tgz";
      path = fetchurl {
        name = "_vscode_vsce_sign_alpine_arm64___vsce_sign_alpine_arm64_2.0.8.tgz";
        url  = "https://registry.yarnpkg.com/@vscode/vsce-sign-alpine-arm64/-/vsce-sign-alpine-arm64-2.0.8.tgz";
        sha512 = "3HSEDf4R2zhI3/eckZPWBoeFUiLpnG9O0/NBW8xCM3j+Ri0uhmOPvCDuCYsUmIsFVUJETaMu+JMY2DF8v8hNPg==";
      };
    }
    {
      name = "_vscode_vsce_sign_alpine_x64___vsce_sign_alpine_x64_2.0.8.tgz";
      path = fetchurl {
        name = "_vscode_vsce_sign_alpine_x64___vsce_sign_alpine_x64_2.0.8.tgz";
        url  = "https://registry.yarnpkg.com/@vscode/vsce-sign-alpine-x64/-/vsce-sign-alpine-x64-2.0.8.tgz";
        sha512 = "rHbdV7+esCVn/t8KnbSN9CyMGImAmGnxFb1K9d2uSrt0WNPYfL12FGFekhz2yI8sFhIhyxD+vIKTSp9+kLx+5A==";
      };
    }
    {
      name = "_vscode_vsce_sign_darwin_arm64___vsce_sign_darwin_arm64_2.0.8.tgz";
      path = fetchurl {
        name = "_vscode_vsce_sign_darwin_arm64___vsce_sign_darwin_arm64_2.0.8.tgz";
        url  = "https://registry.yarnpkg.com/@vscode/vsce-sign-darwin-arm64/-/vsce-sign-darwin-arm64-2.0.8.tgz";
        sha512 = "/JSzSLCbXSlc+X7PfmHWnXczFHRmKURCwN1MGmJXjUJlWHgTDpaqjaJNMnBNqruyrbb6LRE/DMXTfRY9iwr4jA==";
      };
    }
    {
      name = "_vscode_vsce_sign_darwin_x64___vsce_sign_darwin_x64_2.0.8.tgz";
      path = fetchurl {
        name = "_vscode_vsce_sign_darwin_x64___vsce_sign_darwin_x64_2.0.8.tgz";
        url  = "https://registry.yarnpkg.com/@vscode/vsce-sign-darwin-x64/-/vsce-sign-darwin-x64-2.0.8.tgz";
        sha512 = "iowH17iKIaAiC6TNGIksLmwtcKOHh/HT/pwKHwPZnuTLvdKWZ/8VOT+MphEt71EcWttohqUXx41SjdiCfUPBiA==";
      };
    }
    {
      name = "_vscode_vsce_sign_linux_arm64___vsce_sign_linux_arm64_2.0.8.tgz";
      path = fetchurl {
        name = "_vscode_vsce_sign_linux_arm64___vsce_sign_linux_arm64_2.0.8.tgz";
        url  = "https://registry.yarnpkg.com/@vscode/vsce-sign-linux-arm64/-/vsce-sign-linux-arm64-2.0.8.tgz";
        sha512 = "94aBLOVdO6eAOylUsyJ40/BdHtRrHuKAa/29KNOci2QtwUBAH9jTWJLpn1Yv+xjlUOaSjQC8UlAUtjqz/g6FPA==";
      };
    }
    {
      name = "_vscode_vsce_sign_linux_arm___vsce_sign_linux_arm_2.0.8.tgz";
      path = fetchurl {
        name = "_vscode_vsce_sign_linux_arm___vsce_sign_linux_arm_2.0.8.tgz";
        url  = "https://registry.yarnpkg.com/@vscode/vsce-sign-linux-arm/-/vsce-sign-linux-arm-2.0.8.tgz";
        sha512 = "SVzcxe2fx+1meLyO745eUiywrRDQIXwK/oZcwTrzYEkoVh4Val4/8CtDHIc5Z3EhHnwVBnqGqsbNwkR44k7rXA==";
      };
    }
    {
      name = "_vscode_vsce_sign_linux_x64___vsce_sign_linux_x64_2.0.8.tgz";
      path = fetchurl {
        name = "_vscode_vsce_sign_linux_x64___vsce_sign_linux_x64_2.0.8.tgz";
        url  = "https://registry.yarnpkg.com/@vscode/vsce-sign-linux-x64/-/vsce-sign-linux-x64-2.0.8.tgz";
        sha512 = "i55pKFRMF1nR94CMcFHbr3VQz7rQ8DFURvUd2Jymcbtv8qzhPX2otIHWzkcmAVr4dQApbYYCvRPjbP+i12ImQQ==";
      };
    }
    {
      name = "_vscode_vsce_sign_win32_arm64___vsce_sign_win32_arm64_2.0.8.tgz";
      path = fetchurl {
        name = "_vscode_vsce_sign_win32_arm64___vsce_sign_win32_arm64_2.0.8.tgz";
        url  = "https://registry.yarnpkg.com/@vscode/vsce-sign-win32-arm64/-/vsce-sign-win32-arm64-2.0.8.tgz";
        sha512 = "2CoVlRNow2XkNboxlfx8hGdKLR2hvyBRg1O8gafx8I4F+scm1MLHdGcYV3+u3jXDsJaiSyDshTO5vPcLjQpVug==";
      };
    }
    {
      name = "_vscode_vsce_sign_win32_x64___vsce_sign_win32_x64_2.0.8.tgz";
      path = fetchurl {
        name = "_vscode_vsce_sign_win32_x64___vsce_sign_win32_x64_2.0.8.tgz";
        url  = "https://registry.yarnpkg.com/@vscode/vsce-sign-win32-x64/-/vsce-sign-win32-x64-2.0.8.tgz";
        sha512 = "93c+KXIvOsLlNLMEPtQBgJJgn2eaypv3G3+4O9RailUQTh9zL3ul/Fhnqf0O+NKOGKky9d/v+GYWhBwsAjZaww==";
      };
    }
    {
      name = "_vscode_vsce_sign___vsce_sign_2.1.1.tgz";
      path = fetchurl {
        name = "_vscode_vsce_sign___vsce_sign_2.1.1.tgz";
        url  = "https://registry.yarnpkg.com/@vscode/vsce-sign/-/vsce-sign-2.1.1.tgz";
        sha512 = "Fm9SrvxonXpmzN0eKHKS/AHb/3Gc19c7SkGfSnhYOGPiLy2o8hJlIzx314IVSH//uEiKaAbE40P47wwFtyDByg==";
      };
    }
    {
      name = "_vscode_vsce___vsce_4.1.1.tgz";
      path = fetchurl {
        name = "_vscode_vsce___vsce_4.1.1.tgz";
        url  = "https://registry.yarnpkg.com/@vscode/vsce/-/vsce-4.1.1.tgz";
        sha512 = "JYw4KtAmePIik4F+sGZo8GAfX6IApSQTBhXb28ivfmbzUoojfJHL9mupjV0E/cckzSdrxdu4jUCj8tKDddV5kQ==";
      };
    }
    {
      name = "agent_base___agent_base_7.1.4.tgz";
      path = fetchurl {
        name = "agent_base___agent_base_7.1.4.tgz";
        url  = "https://registry.yarnpkg.com/agent-base/-/agent-base-7.1.4.tgz";
        sha512 = "MnA+YT8fwfJPgBx3m60MNqakm30XOkyIoH1y6huTQvC0PwZG7ki8NacLBcrPbNoo8vEZy7Jpuk7+jMO+CUovTQ==";
      };
    }
    {
      name = "ansi_regex___ansi_regex_5.0.1.tgz";
      path = fetchurl {
        name = "ansi_regex___ansi_regex_5.0.1.tgz";
        url  = "https://registry.yarnpkg.com/ansi-regex/-/ansi-regex-5.0.1.tgz";
        sha512 = "quJQXlTSUGL2LH9SUXo8VwsY4soanhgo6LNSm84E1LBcE8s3O0wpdiRzyR9z/ZZJMlMWv37qOOb9pdJlMUEKFQ==";
      };
    }
    {
      name = "ansi_styles___ansi_styles_3.2.1.tgz";
      path = fetchurl {
        name = "ansi_styles___ansi_styles_3.2.1.tgz";
        url  = "https://registry.yarnpkg.com/ansi-styles/-/ansi-styles-3.2.1.tgz";
        sha512 = "VT0ZI6kZRdTh8YyJw3SMbYm/u+NqfsAxEpWO0Pf9sq8/e94WxxOpPKx9FR1FlyCtOVDNOQ+8ntlqFxiRc+r5qA==";
      };
    }
    {
      name = "ansi_styles___ansi_styles_4.3.0.tgz";
      path = fetchurl {
        name = "ansi_styles___ansi_styles_4.3.0.tgz";
        url  = "https://registry.yarnpkg.com/ansi-styles/-/ansi-styles-4.3.0.tgz";
        sha512 = "zbB9rCJAT1rbjiVDb2hqKFHNYLxgtk8NURxZ3IZwD3F6NtxbXZQCnnSi1Lkx+IDohdPlFp222wVALIheZJQSEg==";
      };
    }
    {
      name = "argparse___argparse_2.0.1.tgz";
      path = fetchurl {
        name = "argparse___argparse_2.0.1.tgz";
        url  = "https://registry.yarnpkg.com/argparse/-/argparse-2.0.1.tgz";
        sha512 = "8+9WqebbFzpX9OR+Wa6O29asIogeRMzcGtAINdpMHHyAg10f05aSFVBbcEqGf/PXw1EjAZ+q2/bEBg3DvurK3Q==";
      };
    }
    {
      name = "azure_devops_node_api___azure_devops_node_api_11.2.0.tgz";
      path = fetchurl {
        name = "azure_devops_node_api___azure_devops_node_api_11.2.0.tgz";
        url  = "https://registry.yarnpkg.com/azure-devops-node-api/-/azure-devops-node-api-11.2.0.tgz";
        sha512 = "XdiGPhrpaT5J8wdERRKs5g8E0Zy1pvOYTli7z9E8nmOn3YGp4FhtjhrOyFmX/8veWCwdI69mCHKJw6l+4J/bHA==";
      };
    }
    {
      name = "azure_devops_node_api___azure_devops_node_api_12.5.0.tgz";
      path = fetchurl {
        name = "azure_devops_node_api___azure_devops_node_api_12.5.0.tgz";
        url  = "https://registry.yarnpkg.com/azure-devops-node-api/-/azure-devops-node-api-12.5.0.tgz";
        sha512 = "R5eFskGvOm3U/GzeAuxRkUsAl0hrAwGgWn6zAd2KrZmrEhWZVqLew4OOupbQlXUuojUzpGtq62SmdhJ06N88og==";
      };
    }
    {
      name = "balanced_match___balanced_match_1.0.2.tgz";
      path = fetchurl {
        name = "balanced_match___balanced_match_1.0.2.tgz";
        url  = "https://registry.yarnpkg.com/balanced-match/-/balanced-match-1.0.2.tgz";
        sha512 = "3oSeUO0TMV67hN1AmbXsK4yaqU7tjiHlbxRDZOpH0KW9+CeX4bRAaX0Anxt0tx2MrpRpWwQaPwIlISEJhYU5Pw==";
      };
    }
    {
      name = "balanced_match___balanced_match_4.0.4.tgz";
      path = fetchurl {
        name = "balanced_match___balanced_match_4.0.4.tgz";
        url  = "https://registry.yarnpkg.com/balanced-match/-/balanced-match-4.0.4.tgz";
        sha512 = "BLrgEcRTwX2o6gGxGOCNyMvGSp35YofuYzw9h1IMTRmKqttAZZVU67bdb9Pr2vUHA8+j3i2tJfjO6C6+4myGTA==";
      };
    }
    {
      name = "base64_js___base64_js_1.5.1.tgz";
      path = fetchurl {
        name = "base64_js___base64_js_1.5.1.tgz";
        url  = "https://registry.yarnpkg.com/base64-js/-/base64-js-1.5.1.tgz";
        sha512 = "AKpaYlHn8t4SVbOHCy+b5+KKgvR4vrsD8vbvrbiQJps7fKDTkjkDry6ji0rUJjC0kzbNePLwzxq8iypo41qeWA==";
      };
    }
    {
      name = "binaryextensions___binaryextensions_6.11.0.tgz";
      path = fetchurl {
        name = "binaryextensions___binaryextensions_6.11.0.tgz";
        url  = "https://registry.yarnpkg.com/binaryextensions/-/binaryextensions-6.11.0.tgz";
        sha512 = "sXnYK/Ij80TO3lcqZVV2YgfKN5QjUWIRk/XSm2J/4bd/lPko3lvk0O4ZppH6m+6hB2/GTu+ptNwVFe1xh+QLQw==";
      };
    }
    {
      name = "bl___bl_4.1.0.tgz";
      path = fetchurl {
        name = "bl___bl_4.1.0.tgz";
        url  = "https://registry.yarnpkg.com/bl/-/bl-4.1.0.tgz";
        sha512 = "1W07cM9gS6DcLperZfFSj+bWLtaPGSOHWhPiGzXmvVJbRLdG82sH/Kn8EtW1VqWVA54AKf2h5k5BbnIbwF3h6w==";
      };
    }
    {
      name = "boolbase___boolbase_1.0.0.tgz";
      path = fetchurl {
        name = "boolbase___boolbase_1.0.0.tgz";
        url  = "https://registry.yarnpkg.com/boolbase/-/boolbase-1.0.0.tgz";
        sha512 = "JZOSA7Mo9sNGB8+UjSgzdLtokWAky1zbztM3WRLCbZ70/3cTANmQmOdR7y2g+J0e2WXywy1yS468tY+IruqEww==";
      };
    }
    {
      name = "boundary___boundary_2.0.0.tgz";
      path = fetchurl {
        name = "boundary___boundary_2.0.0.tgz";
        url  = "https://registry.yarnpkg.com/boundary/-/boundary-2.0.0.tgz";
        sha512 = "rJKn5ooC9u8q13IMCrW0RSp31pxBCHE3y9V/tp3TdWSLf8Em3p6Di4NBpfzbJge9YjjFEsD0RtFEjtvHL5VyEA==";
      };
    }
    {
      name = "brace_expansion___brace_expansion_1.1.22.tgz";
      path = fetchurl {
        name = "brace_expansion___brace_expansion_1.1.22.tgz";
        url  = "https://registry.yarnpkg.com/brace-expansion/-/brace-expansion-1.1.22.tgz";
        sha512 = "CKLDTuSsN0+r1ThM0WkzzBI7dnPI6xEGfa/JnVYIK9JNBA1N1NyPwXVHor//NKD/y3sDxp764sZdLhFK7pH8XQ==";
      };
    }
    {
      name = "brace_expansion___brace_expansion_5.1.4.tgz";
      path = fetchurl {
        name = "brace_expansion___brace_expansion_5.1.4.tgz";
        url  = "https://registry.yarnpkg.com/brace-expansion/-/brace-expansion-5.1.4.tgz";
        sha512 = "67xbBmHsLUybwUsV3GakzDq/IcaE7bdwqj3BVasf47RkxthHS8jWUTDVydoODGiIUJbsgqDlII9SAIA83YlfHQ==";
      };
    }
    {
      name = "buffer_crc32___buffer_crc32_0.2.13.tgz";
      path = fetchurl {
        name = "buffer_crc32___buffer_crc32_0.2.13.tgz";
        url  = "https://registry.yarnpkg.com/buffer-crc32/-/buffer-crc32-0.2.13.tgz";
        sha512 = "VO9Ht/+p3SN7SKWqcrgEzjGbRSJYTx+Q1pTQC0wrWqHx0vpJraQ6GtHx8tvcg1rlK1byhU5gccxgOgj7B0TDkQ==";
      };
    }
    {
      name = "buffer_equal_constant_time___buffer_equal_constant_time_1.0.1.tgz";
      path = fetchurl {
        name = "buffer_equal_constant_time___buffer_equal_constant_time_1.0.1.tgz";
        url  = "https://registry.yarnpkg.com/buffer-equal-constant-time/-/buffer-equal-constant-time-1.0.1.tgz";
        sha512 = "zRpUiDwd/xk6ADqPMATG8vc9VPrkck7T07OIx0gnjmJAnHnTVXNQG3vfvWNuiZIkwu9KrKdA1iJKfsfTVxE6NA==";
      };
    }
    {
      name = "buffer___buffer_5.7.1.tgz";
      path = fetchurl {
        name = "buffer___buffer_5.7.1.tgz";
        url  = "https://registry.yarnpkg.com/buffer/-/buffer-5.7.1.tgz";
        sha512 = "EHcyIPBQ4BSGlvjB16k5KgAJ27CIsHY/2JBmCRReo48y9rQ3MaUzWX3KVlBa4U7MyX02HdVj0K7C3WaB3ju7FQ==";
      };
    }
    {
      name = "bundle_name___bundle_name_4.1.1.tgz";
      path = fetchurl {
        name = "bundle_name___bundle_name_4.1.1.tgz";
        url  = "https://registry.yarnpkg.com/bundle-name/-/bundle-name-4.1.1.tgz";
        sha512 = "DdH81/zPLVS11EUgWq3tEu/xn+EzljlMYooDNdzWEnFha3R3NBMpMV1UqYIpjYHV/SgpFKMIX1Oh7o06SjM/oA==";
      };
    }
    {
      name = "call_bind_apply_helpers___call_bind_apply_helpers_1.0.2.tgz";
      path = fetchurl {
        name = "call_bind_apply_helpers___call_bind_apply_helpers_1.0.2.tgz";
        url  = "https://registry.yarnpkg.com/call-bind-apply-helpers/-/call-bind-apply-helpers-1.0.2.tgz";
        sha512 = "Sp1ablJ0ivDkSzjcaJdxEunN5/XvksFJ2sMBFfq6x0ryhQV/2b/KwFe21cMpmHtPOSij8K99/wSfoEuTObmuMQ==";
      };
    }
    {
      name = "call_bound___call_bound_1.0.4.tgz";
      path = fetchurl {
        name = "call_bound___call_bound_1.0.4.tgz";
        url  = "https://registry.yarnpkg.com/call-bound/-/call-bound-1.0.4.tgz";
        sha512 = "+ys997U96po4Kx/ABpBCqhA9EuxJaQWDQg7295H4hBphv3IZg0boBKuwYpt4YXp6MZ5AmZQnU/tyMTlRpaSejg==";
      };
    }
    {
      name = "chalk___chalk_2.4.2.tgz";
      path = fetchurl {
        name = "chalk___chalk_2.4.2.tgz";
        url  = "https://registry.yarnpkg.com/chalk/-/chalk-2.4.2.tgz";
        sha512 = "Mti+f9lpJNcwF4tWV8/OrTTtF1gZi+f8FqlyAdouralcFWFQWF2+NgCHShjkCb+IFBLq9buZwE1xckQU4peSuQ==";
      };
    }
    {
      name = "chardet___chardet_2.2.0.tgz";
      path = fetchurl {
        name = "chardet___chardet_2.2.0.tgz";
        url  = "https://registry.yarnpkg.com/chardet/-/chardet-2.2.0.tgz";
        sha512 = "rddelWYNPRrXq6PtNEN2S3f6t9ILzvqaN5pVgi4kqt9jHQaXIial9PznB5iSPVlQSLNaaH22ItWz3EJtQ10+OA==";
      };
    }
    {
      name = "cheerio_select___cheerio_select_2.1.0.tgz";
      path = fetchurl {
        name = "cheerio_select___cheerio_select_2.1.0.tgz";
        url  = "https://registry.yarnpkg.com/cheerio-select/-/cheerio-select-2.1.0.tgz";
        sha512 = "9v9kG0LvzrlcungtnJtpGNxY+fzECQKhK4EGJX2vByejiMX84MFNQw4UxPJl3bFbTMw+Dfs37XaIkCwTZfLh4g==";
      };
    }
    {
      name = "cheerio___cheerio_1.2.0.tgz";
      path = fetchurl {
        name = "cheerio___cheerio_1.2.0.tgz";
        url  = "https://registry.yarnpkg.com/cheerio/-/cheerio-1.2.0.tgz";
        sha512 = "WDrybc/gKFpTYQutKIK6UvfcuxijIZfMfXaYm8NMsPQxSYvf+13fXUJ4rztGGbJcBQ/GF55gvrZ0Bc0bj/mqvg==";
      };
    }
    {
      name = "chownr___chownr_1.1.4.tgz";
      path = fetchurl {
        name = "chownr___chownr_1.1.4.tgz";
        url  = "https://registry.yarnpkg.com/chownr/-/chownr-1.1.4.tgz";
        sha512 = "jJ0bqzaylmJtVnNgzTeSOs8DPavpbYgEr/b0YL8/2GO3xJEhInFmhKMUnEJQjZumK7KXGFhUy89PrsJWlakBVg==";
      };
    }
    {
      name = "ci_info___ci_info_4.5.0.tgz";
      path = fetchurl {
        name = "ci_info___ci_info_4.5.0.tgz";
        url  = "https://registry.yarnpkg.com/ci-info/-/ci-info-4.5.0.tgz";
        sha512 = "d1uM8k5UZEyPza1n/MG3ko8nKupKN0KJpFsipgPcgaCCvV+IqIfJ+NzTjetlLM+UcXZx3+cLrNr76+eAO7G1Mw==";
      };
    }
    {
      name = "cli_width___cli_width_4.1.0.tgz";
      path = fetchurl {
        name = "cli_width___cli_width_4.1.0.tgz";
        url  = "https://registry.yarnpkg.com/cli-width/-/cli-width-4.1.0.tgz";
        sha512 = "ouuZd4/dm2Sw5Gmqy6bGyNNNe1qt9RpmxveLSO7KcgsTnU7RXfsw+/bukWGo1abgBiMAic068rclZsO4IWmmxQ==";
      };
    }
    {
      name = "cockatiel___cockatiel_3.2.1.tgz";
      path = fetchurl {
        name = "cockatiel___cockatiel_3.2.1.tgz";
        url  = "https://registry.yarnpkg.com/cockatiel/-/cockatiel-3.2.1.tgz";
        sha512 = "gfrHV6ZPkquExvMh9IOkKsBzNDk6sDuZ6DdBGUBkvFnTCqCxzpuq48RySgP0AnaqQkw2zynOFj9yly6T1Q2G5Q==";
      };
    }
    {
      name = "color_convert___color_convert_1.9.3.tgz";
      path = fetchurl {
        name = "color_convert___color_convert_1.9.3.tgz";
        url  = "https://registry.yarnpkg.com/color-convert/-/color-convert-1.9.3.tgz";
        sha512 = "QfAUtd+vFdAtFQcC8CCyYt1fYWxSqAiK2cSD6zDB8N3cpsEBAvRxp9zOGg6G/SHHJYAT88/az/IuDGALsNVbGg==";
      };
    }
    {
      name = "color_convert___color_convert_2.0.1.tgz";
      path = fetchurl {
        name = "color_convert___color_convert_2.0.1.tgz";
        url  = "https://registry.yarnpkg.com/color-convert/-/color-convert-2.0.1.tgz";
        sha512 = "RRECPsj7iu/xb5oKYcsFHSppFNnsj/52OVTRKb4zP5onXwVF3zVmmToNcOfGC+CRDpfK/U584fMg38ZHCaElKQ==";
      };
    }
    {
      name = "color_name___color_name_1.1.3.tgz";
      path = fetchurl {
        name = "color_name___color_name_1.1.3.tgz";
        url  = "https://registry.yarnpkg.com/color-name/-/color-name-1.1.3.tgz";
        sha512 = "72fSenhMw2HZMTVHeCA9KCmpEIbzWiQsjN+BHcBbS9vr1mtt+vJjPdksIBNUmKAW8TFUDPJK5SUU3QhE9NEXDw==";
      };
    }
    {
      name = "color_name___color_name_1.1.4.tgz";
      path = fetchurl {
        name = "color_name___color_name_1.1.4.tgz";
        url  = "https://registry.yarnpkg.com/color-name/-/color-name-1.1.4.tgz";
        sha512 = "dOy+3AuW3a2wNbZHIuMZpTcgjGuLU/uBL/ubcZF9OXbDo8ff4O8yVp5Bf0efS8uEoYo5q4Fx7dY9OgQGXgAsQA==";
      };
    }
    {
      name = "commander___commander_12.1.0.tgz";
      path = fetchurl {
        name = "commander___commander_12.1.0.tgz";
        url  = "https://registry.yarnpkg.com/commander/-/commander-12.1.0.tgz";
        sha512 = "Vw8qHK3bZM9y/P10u3Vib8o/DdkvA2OtPtZvD871QKjy74Wj1WSKFILMPRPSdUSx5RFK1arlJzEtA4PkFgnbuA==";
      };
    }
    {
      name = "commander___commander_14.0.3.tgz";
      path = fetchurl {
        name = "commander___commander_14.0.3.tgz";
        url  = "https://registry.yarnpkg.com/commander/-/commander-14.0.3.tgz";
        sha512 = "H+y0Jo/T1RZ9qPP4Eh1pkcQcLRglraJaSLoyOtHxu6AapkjWVCy2Sit1QQ4x3Dng8qDlSsZEet7g5Pq06MvTgw==";
      };
    }
    {
      name = "commander___commander_6.2.1.tgz";
      path = fetchurl {
        name = "commander___commander_6.2.1.tgz";
        url  = "https://registry.yarnpkg.com/commander/-/commander-6.2.1.tgz";
        sha512 = "U7VdrJFnJgo4xjrHpTzu0yrHPGImdsmD95ZlgYSEajAn2JKzDhDTPG9kBTefmObL2w/ngeZnilk+OV9CG3d7UA==";
      };
    }
    {
      name = "concat_map___concat_map_0.0.1.tgz";
      path = fetchurl {
        name = "concat_map___concat_map_0.0.1.tgz";
        url  = "https://registry.yarnpkg.com/concat-map/-/concat-map-0.0.1.tgz";
        sha512 = "/Srv4dswyQNBfohGpz9o6Yb3Gz3SrUDqBH5rTuhGR7ahtlbYKnVxw2bCFMRljaA7EXHaXZ8wsHdodFvbkhKmqg==";
      };
    }
    {
      name = "cross_keychain___cross_keychain_1.1.0.tgz";
      path = fetchurl {
        name = "cross_keychain___cross_keychain_1.1.0.tgz";
        url  = "https://registry.yarnpkg.com/cross-keychain/-/cross-keychain-1.1.0.tgz";
        sha512 = "244DWNdGepLKD5vEn3reZqwzZFiE/LD4U+XV9IaXQbtIXKvQkf0VkRaOj/9vPYauPdR12PSGB3U0cE7jJi3WTQ==";
      };
    }
    {
      name = "css_select___css_select_5.2.2.tgz";
      path = fetchurl {
        name = "css_select___css_select_5.2.2.tgz";
        url  = "https://registry.yarnpkg.com/css-select/-/css-select-5.2.2.tgz";
        sha512 = "TizTzUddG/xYLA3NXodFM0fSbNizXjOKhqiQQwvhlspadZokn1KDy0NZFS0wuEubIYAV5/c1/lAr0TaaFXEXzw==";
      };
    }
    {
      name = "css_what___css_what_6.2.2.tgz";
      path = fetchurl {
        name = "css_what___css_what_6.2.2.tgz";
        url  = "https://registry.yarnpkg.com/css-what/-/css-what-6.2.2.tgz";
        sha512 = "u/O3vwbptzhMs3L1fQE82ZSLHQQfto5gyZzwteVIEyeaY5Fc7R4dapF/BvRoSYFeqfBk4m0V1Vafq5Pjv25wvA==";
      };
    }
    {
      name = "debug___debug_4.4.3.tgz";
      path = fetchurl {
        name = "debug___debug_4.4.3.tgz";
        url  = "https://registry.yarnpkg.com/debug/-/debug-4.4.3.tgz";
        sha512 = "RGwwWnwQvkVfavKVt22FGLw+xYSdzARwm0ru6DhTVA3umU5hZc28V3kO4stgYryrTlLpuvgI9GiijltAjNbcqA==";
      };
    }
    {
      name = "decompress_response___decompress_response_6.0.0.tgz";
      path = fetchurl {
        name = "decompress_response___decompress_response_6.0.0.tgz";
        url  = "https://registry.yarnpkg.com/decompress-response/-/decompress-response-6.0.0.tgz";
        sha512 = "aW35yZM6Bb/4oJlZncMH2LCoZtJXTRxES17vE3hoRiowU2kWHaJKFkSBDnDR+cm9J+9QhXmREyIfv0pji9ejCQ==";
      };
    }
    {
      name = "deep_extend___deep_extend_0.6.0.tgz";
      path = fetchurl {
        name = "deep_extend___deep_extend_0.6.0.tgz";
        url  = "https://registry.yarnpkg.com/deep-extend/-/deep-extend-0.6.0.tgz";
        sha512 = "LOHxIOaPYdHlJRtCQfDIVZtfw/ufM8+rVj649RIHzcm/vGwQRXFt6OPqIFWsm2XEMrNIEtWR64sY1LEKD2vAOA==";
      };
    }
    {
      name = "default_browser_id___default_browser_id_5.0.1.tgz";
      path = fetchurl {
        name = "default_browser_id___default_browser_id_5.0.1.tgz";
        url  = "https://registry.yarnpkg.com/default-browser-id/-/default-browser-id-5.0.1.tgz";
        sha512 = "x1VCxdX4t+8wVfd1so/9w+vQ4vx7lKd2Qp5tDRutErwmR85OgmfX7RlLRMWafRMY7hbEiXIbudNrjOAPa/hL8Q==";
      };
    }
    {
      name = "default_browser___default_browser_5.5.1.tgz";
      path = fetchurl {
        name = "default_browser___default_browser_5.5.1.tgz";
        url  = "https://registry.yarnpkg.com/default-browser/-/default-browser-5.5.1.tgz";
        sha512 = "m1pAzaJgZ/gssEqlOhJkPJp8Xly7QyW6xcrkUa2KKcDeDSEMP7X8xipU3snUcfisTQx0w1AGae+9UtJSfVnXGw==";
      };
    }
    {
      name = "define_data_property___define_data_property_1.1.4.tgz";
      path = fetchurl {
        name = "define_data_property___define_data_property_1.1.4.tgz";
        url  = "https://registry.yarnpkg.com/define-data-property/-/define-data-property-1.1.4.tgz";
        sha512 = "rBMvIzlpA8v6E+SJZoo++HAYqsLrkg7MSfIinMPFhmkorw7X+dOXVJQs+QT69zGkzMyfDnIMN2Wid1+NbL3T+A==";
      };
    }
    {
      name = "define_lazy_prop___define_lazy_prop_3.0.0.tgz";
      path = fetchurl {
        name = "define_lazy_prop___define_lazy_prop_3.0.0.tgz";
        url  = "https://registry.yarnpkg.com/define-lazy-prop/-/define-lazy-prop-3.0.0.tgz";
        sha512 = "N+MeXYoqr3pOgn8xfyRPREN7gHakLYjhsHhWGT3fWAiL4IkAt0iDw14QiiEm2bE30c5XX5q0FtAA3CK5f9/BUg==";
      };
    }
    {
      name = "define_properties___define_properties_1.2.1.tgz";
      path = fetchurl {
        name = "define_properties___define_properties_1.2.1.tgz";
        url  = "https://registry.yarnpkg.com/define-properties/-/define-properties-1.2.1.tgz";
        sha512 = "8QmQKqEASLd5nx0U1B1okLElbUuuttJ/AnYmRXbbbGDWh6uS208EjD4Xqq/I9wK7u0v6O08XhTWnt5XtEbR6Dg==";
      };
    }
    {
      name = "detect_libc___detect_libc_2.1.2.tgz";
      path = fetchurl {
        name = "detect_libc___detect_libc_2.1.2.tgz";
        url  = "https://registry.yarnpkg.com/detect-libc/-/detect-libc-2.1.2.tgz";
        sha512 = "Btj2BOOO83o3WyH59e8MgXsxEQVcarkUOpEYrubB0urwnN10yQ364rsiByU11nZlqWYZm05i/of7io4mzihBtQ==";
      };
    }
    {
      name = "dom_serializer___dom_serializer_2.0.0.tgz";
      path = fetchurl {
        name = "dom_serializer___dom_serializer_2.0.0.tgz";
        url  = "https://registry.yarnpkg.com/dom-serializer/-/dom-serializer-2.0.0.tgz";
        sha512 = "wIkAryiqt/nV5EQKqQpo3SToSOV9J0DnbJqwK7Wv/Trc92zIAYZ4FlMu+JPFW1DfGFt81ZTCGgDEabffXeLyJg==";
      };
    }
    {
      name = "domelementtype___domelementtype_2.3.0.tgz";
      path = fetchurl {
        name = "domelementtype___domelementtype_2.3.0.tgz";
        url  = "https://registry.yarnpkg.com/domelementtype/-/domelementtype-2.3.0.tgz";
        sha512 = "OLETBj6w0OsagBwdXnPdN0cnMfF9opN69co+7ZrbfPGrdpPVNBUj02spi6B1N7wChLQiPn4CSH/zJvXw56gmHw==";
      };
    }
    {
      name = "domhandler___domhandler_5.0.3.tgz";
      path = fetchurl {
        name = "domhandler___domhandler_5.0.3.tgz";
        url  = "https://registry.yarnpkg.com/domhandler/-/domhandler-5.0.3.tgz";
        sha512 = "cgwlv/1iFQiFnU96XXgROh8xTeetsnJiDsTc7TYCLFd9+/WNkIqPTxiM/8pSd8VIrhXGTf1Ny1q1hquVqDJB5w==";
      };
    }
    {
      name = "domutils___domutils_3.2.2.tgz";
      path = fetchurl {
        name = "domutils___domutils_3.2.2.tgz";
        url  = "https://registry.yarnpkg.com/domutils/-/domutils-3.2.2.tgz";
        sha512 = "6kZKyUajlDuqlHKVX1w7gyslj9MPIXzIFiz/rGu35uC1wMi+kMhQwGhl4lt9unC9Vb9INnY9Z3/ZA3+FhASLaw==";
      };
    }
    {
      name = "dunder_proto___dunder_proto_1.0.1.tgz";
      path = fetchurl {
        name = "dunder_proto___dunder_proto_1.0.1.tgz";
        url  = "https://registry.yarnpkg.com/dunder-proto/-/dunder-proto-1.0.1.tgz";
        sha512 = "KIN/nDJBQRcXw0MLVhZE9iQHmG68qAVIBg9CqmUYjmQIhgij9U5MFvrqkUL5FbtyyzZuOeOt0zdeRe4UY7ct+A==";
      };
    }
    {
      name = "ecdsa_sig_formatter___ecdsa_sig_formatter_1.0.11.tgz";
      path = fetchurl {
        name = "ecdsa_sig_formatter___ecdsa_sig_formatter_1.0.11.tgz";
        url  = "https://registry.yarnpkg.com/ecdsa-sig-formatter/-/ecdsa-sig-formatter-1.0.11.tgz";
        sha512 = "nagl3RYrbNv6kQkeJIpt6NJZy8twLB/2vtz6yN9Z4vRKHN4/QZJIEbqohALSgwKdnksuY3k5Addp5lg8sVoVcQ==";
      };
    }
    {
      name = "editions___editions_6.22.0.tgz";
      path = fetchurl {
        name = "editions___editions_6.22.0.tgz";
        url  = "https://registry.yarnpkg.com/editions/-/editions-6.22.0.tgz";
        sha512 = "UgGlf8IW75je7HZjNDpJdCv4cGJWIi6yumFdZ0R7A8/CIhQiWUjyGLCxdHpd8bmyD1gnkfUNK0oeOXqUS2cpfQ==";
      };
    }
    {
      name = "emoji_regex___emoji_regex_8.0.0.tgz";
      path = fetchurl {
        name = "emoji_regex___emoji_regex_8.0.0.tgz";
        url  = "https://registry.yarnpkg.com/emoji-regex/-/emoji-regex-8.0.0.tgz";
        sha512 = "MSjYzcWNOA0ewAHpz0MxpYFvwg6yjy1NG3xteoqz644VCo/RPgnr1/GGt+ic3iJTzQ8Eu3TdM14SawnVUmGE6A==";
      };
    }
    {
      name = "encoding_sniffer___encoding_sniffer_0.2.1.tgz";
      path = fetchurl {
        name = "encoding_sniffer___encoding_sniffer_0.2.1.tgz";
        url  = "https://registry.yarnpkg.com/encoding-sniffer/-/encoding-sniffer-0.2.1.tgz";
        sha512 = "5gvq20T6vfpekVtqrYQsSCFZ1wEg5+wW0/QaZMWkFr6BqD3NfKs0rLCx4rrVlSWJeZb5NBJgVLswK/w2MWU+Gw==";
      };
    }
    {
      name = "end_of_stream___end_of_stream_1.4.5.tgz";
      path = fetchurl {
        name = "end_of_stream___end_of_stream_1.4.5.tgz";
        url  = "https://registry.yarnpkg.com/end-of-stream/-/end-of-stream-1.4.5.tgz";
        sha512 = "ooEGc6HP26xXq/N+GCGOT0JKCLDGrq2bQUZrQ7gyrJiZANJ/8YDTxTpQBXGMn+WbIQXNVpyWymm7KYVICQnyOg==";
      };
    }
    {
      name = "entities___entities_4.5.0.tgz";
      path = fetchurl {
        name = "entities___entities_4.5.0.tgz";
        url  = "https://registry.yarnpkg.com/entities/-/entities-4.5.0.tgz";
        sha512 = "V0hjH4dGPh9Ao5p0MoRY6BVqtwCjhz6vI5LT8AJ55H+4g9/4vbHx1I54fS0XuclLhDHArPQCiMjDxjaL8fPxhw==";
      };
    }
    {
      name = "entities___entities_6.0.1.tgz";
      path = fetchurl {
        name = "entities___entities_6.0.1.tgz";
        url  = "https://registry.yarnpkg.com/entities/-/entities-6.0.1.tgz";
        sha512 = "aN97NXWF6AWBTahfVOIrB/NShkzi5H7F9r1s9mD3cDj4Ko5f2qhhVoYMibXF7GlLveb/D2ioWay8lxI97Ven3g==";
      };
    }
    {
      name = "entities___entities_7.0.1.tgz";
      path = fetchurl {
        name = "entities___entities_7.0.1.tgz";
        url  = "https://registry.yarnpkg.com/entities/-/entities-7.0.1.tgz";
        sha512 = "TWrgLOFUQTH994YUyl1yT4uyavY5nNB5muff+RtWaqNVCAK408b5ZnnbNAUEWLTCpum9w6arT70i1XdQ4UeOPA==";
      };
    }
    {
      name = "entities___entities_9.0.0.tgz";
      path = fetchurl {
        name = "entities___entities_9.0.0.tgz";
        url  = "https://registry.yarnpkg.com/entities/-/entities-9.0.0.tgz";
        sha512 = "oJFNDJg3kTPwAD1cNn2+WmUq4wFoo09npc3Ydf1D7ED4smRiWrsKnaLxykrTWgyGEcusc87P5dxlAleol9kpkg==";
      };
    }
    {
      name = "entities___entities_2.1.0.tgz";
      path = fetchurl {
        name = "entities___entities_2.1.0.tgz";
        url  = "https://registry.yarnpkg.com/entities/-/entities-2.1.0.tgz";
        sha512 = "hCx1oky9PFrJ611mf0ifBLBRW8lUUVRlFolb5gWRfIELabBlbp9xZvrqZLZAs+NxFnbfQoeGd8wDkygjg7U85w==";
      };
    }
    {
      name = "es_define_property___es_define_property_1.0.1.tgz";
      path = fetchurl {
        name = "es_define_property___es_define_property_1.0.1.tgz";
        url  = "https://registry.yarnpkg.com/es-define-property/-/es-define-property-1.0.1.tgz";
        sha512 = "e3nRfgfUZ4rNGL232gUgX06QNyyez04KdjFrF+LTRoOXmrOgFKDg4BCdsjW8EnT69eqdYGmRpJwiPVYNrCaW3g==";
      };
    }
    {
      name = "es_errors___es_errors_1.3.0.tgz";
      path = fetchurl {
        name = "es_errors___es_errors_1.3.0.tgz";
        url  = "https://registry.yarnpkg.com/es-errors/-/es-errors-1.3.0.tgz";
        sha512 = "Zf5H2Kxt2xjTvbJvP2ZWLEICxA6j+hAmMzIlypy4xcBg1vKVnx89Wy0GbS+kf5cwCVFFzdCFh2XSCFNULS6csw==";
      };
    }
    {
      name = "es_object_atoms___es_object_atoms_1.1.2.tgz";
      path = fetchurl {
        name = "es_object_atoms___es_object_atoms_1.1.2.tgz";
        url  = "https://registry.yarnpkg.com/es-object-atoms/-/es-object-atoms-1.1.2.tgz";
        sha512 = "HWcBoN6NileqtSydK2FqHbS/LoDd2pqrnQHLyJzBj4kOp/ky2MWMN694xOfkK8/SnUsW2DH7EfyVlydKCsm1Zw==";
      };
    }
    {
      name = "escape_string_regexp___escape_string_regexp_1.0.5.tgz";
      path = fetchurl {
        name = "escape_string_regexp___escape_string_regexp_1.0.5.tgz";
        url  = "https://registry.yarnpkg.com/escape-string-regexp/-/escape-string-regexp-1.0.5.tgz";
        sha512 = "vbRorB5FUQWvla16U8R/qgaFIya2qGzwDrNmCZuYKrbdSUMG6I1ZCGQRefkRVhuOkIGVne7BQ35DSfo1qvJqFg==";
      };
    }
    {
      name = "expand_template___expand_template_2.0.3.tgz";
      path = fetchurl {
        name = "expand_template___expand_template_2.0.3.tgz";
        url  = "https://registry.yarnpkg.com/expand-template/-/expand-template-2.0.3.tgz";
        sha512 = "XYfuKMvj4O35f/pOXLObndIRvyQ+/+6AhODh+OKWj9S9498pHHn/IMszH+gt0fBCRWMNfk1ZSp5x3AifmnI2vg==";
      };
    }
    {
      name = "fd_slicer___fd_slicer_1.1.0.tgz";
      path = fetchurl {
        name = "fd_slicer___fd_slicer_1.1.0.tgz";
        url  = "https://registry.yarnpkg.com/fd-slicer/-/fd-slicer-1.1.0.tgz";
        sha512 = "cE1qsB/VwyQozZ+q1dGxR8LBYNZeofhEdUNGSMbQD3Gw2lAzX9Zb3uIU6Ebc/Fmyjo9AWWfnn0AUCHqtevs/8g==";
      };
    }
    {
      name = "fdir___fdir_6.5.0.tgz";
      path = fetchurl {
        name = "fdir___fdir_6.5.0.tgz";
        url  = "https://registry.yarnpkg.com/fdir/-/fdir-6.5.0.tgz";
        sha512 = "tIbYtZbucOs0BRGqPJkshJUYdL+SDH7dVM8gjy+ERp3WAUjLEFJE+02kanyHtwjWOnwrKYBiwAmM0p4kLJAnXg==";
      };
    }
    {
      name = "fs_constants___fs_constants_1.0.0.tgz";
      path = fetchurl {
        name = "fs_constants___fs_constants_1.0.0.tgz";
        url  = "https://registry.yarnpkg.com/fs-constants/-/fs-constants-1.0.0.tgz";
        sha512 = "y6OAwoSIf7FyjMIv94u+b5rdheZEjzR63GTyZJm5qh4Bi+2YgwLCcI/fPFZkL5PSixOt6ZNKm+w+Hfp/Bciwow==";
      };
    }
    {
      name = "fs.realpath___fs.realpath_1.0.0.tgz";
      path = fetchurl {
        name = "fs.realpath___fs.realpath_1.0.0.tgz";
        url  = "https://registry.yarnpkg.com/fs.realpath/-/fs.realpath-1.0.0.tgz";
        sha512 = "OO0pH2lK6a0hZnAdau5ItzHPI6pUlvI7jMVnxUQRtw4owF2wk8lOSabtGDCTP4Ggrg2MbGnWO9X8K1t4+fGMDw==";
      };
    }
    {
      name = "function_bind___function_bind_1.1.2.tgz";
      path = fetchurl {
        name = "function_bind___function_bind_1.1.2.tgz";
        url  = "https://registry.yarnpkg.com/function-bind/-/function-bind-1.1.2.tgz";
        sha512 = "7XHNxH7qX9xG5mIwxkhumTox/MIRNcOgDrxWsMt2pAr23WHp6MrRlN7FBSFpCpr+oVO0F744iUgR82nJMfG2SA==";
      };
    }
    {
      name = "get_intrinsic___get_intrinsic_1.3.0.tgz";
      path = fetchurl {
        name = "get_intrinsic___get_intrinsic_1.3.0.tgz";
        url  = "https://registry.yarnpkg.com/get-intrinsic/-/get-intrinsic-1.3.0.tgz";
        sha512 = "9fSjSaos/fRIVIp+xSJlE6lfwhES7LNtKaCBIamHsjr2na1BiABJPo0mOjjz8GJDURarmCPGqaiVg5mfjb98CQ==";
      };
    }
    {
      name = "get_proto___get_proto_1.0.1.tgz";
      path = fetchurl {
        name = "get_proto___get_proto_1.0.1.tgz";
        url  = "https://registry.yarnpkg.com/get-proto/-/get-proto-1.0.1.tgz";
        sha512 = "sTSfBjoXBp89JvIKIefqw7U2CCebsc74kiY6awiGogKtoSGbgjYE/G/+l9sF3MWFPNc9IcoOC4ODfKHfxFmp0g==";
      };
    }
    {
      name = "github_from_package___github_from_package_0.0.0.tgz";
      path = fetchurl {
        name = "github_from_package___github_from_package_0.0.0.tgz";
        url  = "https://registry.yarnpkg.com/github-from-package/-/github-from-package-0.0.0.tgz";
        sha512 = "SyHy3T1v2NUXn29OsWdxmK6RwHD+vkj3v8en8AOBZ1wBQ/hCAQ5bAQTD02kW4W9tUp/3Qh6J8r9EvntiyCmOOw==";
      };
    }
    {
      name = "glob___glob_7.2.3.tgz";
      path = fetchurl {
        name = "glob___glob_7.2.3.tgz";
        url  = "https://registry.yarnpkg.com/glob/-/glob-7.2.3.tgz";
        sha512 = "nFR0zLpU2YCaRxwoCJvL6UvCH2JFyFVIvwTLsIf21AuHlMskA1hhTdk+LlYJtOlYt9v6dvszD2BGRqBL+iQK9Q==";
      };
    }
    {
      name = "globalthis___globalthis_1.0.4.tgz";
      path = fetchurl {
        name = "globalthis___globalthis_1.0.4.tgz";
        url  = "https://registry.yarnpkg.com/globalthis/-/globalthis-1.0.4.tgz";
        sha512 = "DpLKbNU4WylpxJykQujfCcwYWiV/Jhm50Goo0wrVILAv5jOr9d+H+UR3PhSCD2rCCEIg0uc+G+muBTwD54JhDQ==";
      };
    }
    {
      name = "gopd___gopd_1.2.0.tgz";
      path = fetchurl {
        name = "gopd___gopd_1.2.0.tgz";
        url  = "https://registry.yarnpkg.com/gopd/-/gopd-1.2.0.tgz";
        sha512 = "ZUKRh6/kUFoAiTAtTYPZJ3hw9wNxx+BIBOijnlG9PnrJsCcSjs1wyyD6vJpaYtgnzDrKYRSqf3OO6Rfa93xsRg==";
      };
    }
    {
      name = "graceful_fs___graceful_fs_4.2.12.tgz";
      path = fetchurl {
        name = "graceful_fs___graceful_fs_4.2.12.tgz";
        url  = "https://registry.yarnpkg.com/graceful-fs/-/graceful-fs-4.2.12.tgz";
        sha512 = "iuyGF2E4oafQfPsRrG2wtY2ILupMhvtdrhzrxB+0VcjsPpSPttpfYdjnGFGsTi5MaJFjI1jOKHPQ6UTbTj9TAw==";
      };
    }
    {
      name = "has_flag___has_flag_3.0.0.tgz";
      path = fetchurl {
        name = "has_flag___has_flag_3.0.0.tgz";
        url  = "https://registry.yarnpkg.com/has-flag/-/has-flag-3.0.0.tgz";
        sha512 = "sKJf1+ceQBr4SMkvQnBDNDtf4TXpVhVGateu0t918bl30FnbE2m4vNLX+VWe/dpjlb+HugGYzW7uQXH98HPEYw==";
      };
    }
    {
      name = "has_property_descriptors___has_property_descriptors_1.0.2.tgz";
      path = fetchurl {
        name = "has_property_descriptors___has_property_descriptors_1.0.2.tgz";
        url  = "https://registry.yarnpkg.com/has-property-descriptors/-/has-property-descriptors-1.0.2.tgz";
        sha512 = "55JNKuIW+vq4Ke1BjOTjM2YctQIvCT7GFzHwmfZPGo5wnrgkid0YQtnAleFSqumZm4az3n2BS+erby5ipJdgrg==";
      };
    }
    {
      name = "has_symbols___has_symbols_1.1.0.tgz";
      path = fetchurl {
        name = "has_symbols___has_symbols_1.1.0.tgz";
        url  = "https://registry.yarnpkg.com/has-symbols/-/has-symbols-1.1.0.tgz";
        sha512 = "1cDNdwJ2Jaohmb3sg4OmKaMBwuC48sYni5HUw2DvsC8LjGTLK9h+eb1X6RyuOHe4hT0ULCW68iomhjUoKUqlPQ==";
      };
    }
    {
      name = "hasown___hasown_2.0.4.tgz";
      path = fetchurl {
        name = "hasown___hasown_2.0.4.tgz";
        url  = "https://registry.yarnpkg.com/hasown/-/hasown-2.0.4.tgz";
        sha512 = "T2UbfbBEF32wiepXIsMlTW9+dDYC6wMh/t/vYA4tuOMKqWz/n3vr1NFSxQiyP+zk2mXsoMA/i/7qV6LKut1t1A==";
      };
    }
    {
      name = "hosted_git_info___hosted_git_info_4.1.0.tgz";
      path = fetchurl {
        name = "hosted_git_info___hosted_git_info_4.1.0.tgz";
        url  = "https://registry.yarnpkg.com/hosted-git-info/-/hosted-git-info-4.1.0.tgz";
        sha512 = "kyCuEOWjJqZuDbRHzL8V93NzQhwIB71oFWSyzVo+KPZI+pnQPPxucdkrOZvkLRnrf5URsQM+IJ09Dw29cRALIA==";
      };
    }
    {
      name = "htmlparser2___htmlparser2_10.1.0.tgz";
      path = fetchurl {
        name = "htmlparser2___htmlparser2_10.1.0.tgz";
        url  = "https://registry.yarnpkg.com/htmlparser2/-/htmlparser2-10.1.0.tgz";
        sha512 = "VTZkM9GWRAtEpveh7MSF6SjjrpNVNNVJfFup7xTY3UpFtm67foy9HDVXneLtFVt4pMz5kZtgNcvCniNFb1hlEQ==";
      };
    }
    {
      name = "http_proxy_agent___http_proxy_agent_7.0.2.tgz";
      path = fetchurl {
        name = "http_proxy_agent___http_proxy_agent_7.0.2.tgz";
        url  = "https://registry.yarnpkg.com/http-proxy-agent/-/http-proxy-agent-7.0.2.tgz";
        sha512 = "T1gkAiYYDWYx3V5Bmyu7HcfcvL7mUrTWiM6yOfa3PIphViJ/gFPbvidQ+veqSOHci/PxBcDabeUNCzpOODJZig==";
      };
    }
    {
      name = "https_proxy_agent___https_proxy_agent_7.0.6.tgz";
      path = fetchurl {
        name = "https_proxy_agent___https_proxy_agent_7.0.6.tgz";
        url  = "https://registry.yarnpkg.com/https-proxy-agent/-/https-proxy-agent-7.0.6.tgz";
        sha512 = "vK9P5/iUfdl95AI+JVyUuIcVtd4ofvtrOr3HNtM2yxC9bnMbEdp3x01OhQNnjb8IJYi38VlTE3mBXwcfvywuSw==";
      };
    }
    {
      name = "iconv_lite___iconv_lite_0.6.3.tgz";
      path = fetchurl {
        name = "iconv_lite___iconv_lite_0.6.3.tgz";
        url  = "https://registry.yarnpkg.com/iconv-lite/-/iconv-lite-0.6.3.tgz";
        sha512 = "4fCk79wshMdzMp2rH06qWrJE4iolqLhCUH+OiuIgU++RB0+94NlDL81atO7GX55uUKueo0txHNtvEyI6D7WdMw==";
      };
    }
    {
      name = "iconv_lite___iconv_lite_0.7.3.tgz";
      path = fetchurl {
        name = "iconv_lite___iconv_lite_0.7.3.tgz";
        url  = "https://registry.yarnpkg.com/iconv-lite/-/iconv-lite-0.7.3.tgz";
        sha512 = "IKXpvIzjnC9XTAUbVBcMfGS0EPaIXtW6v+zr+RRp+hqULEpo0owZax6wyRwPOJbWbzjYspQwusTsfVr0ifh4uQ==";
      };
    }
    {
      name = "ieee754___ieee754_1.2.1.tgz";
      path = fetchurl {
        name = "ieee754___ieee754_1.2.1.tgz";
        url  = "https://registry.yarnpkg.com/ieee754/-/ieee754-1.2.1.tgz";
        sha512 = "dcyqhDvX1C46lXZcVqCpK+FtMRQVdIMN6/Df5js2zouUsqG7I6sFxitIC+7KYK29KdXOLHdu9zL4sFnoVQnqaA==";
      };
    }
    {
      name = "inflight___inflight_1.0.6.tgz";
      path = fetchurl {
        name = "inflight___inflight_1.0.6.tgz";
        url  = "https://registry.yarnpkg.com/inflight/-/inflight-1.0.6.tgz";
        sha512 = "k92I/b08q4wvFscXCLvqfsHCrjrF7yiXsQuIVvVE7N82W3+aqpzuUdBbfhWcy/FZR3/4IgflMgKLOsvPDrGCJA==";
      };
    }
    {
      name = "inherits___inherits_2.0.4.tgz";
      path = fetchurl {
        name = "inherits___inherits_2.0.4.tgz";
        url  = "https://registry.yarnpkg.com/inherits/-/inherits-2.0.4.tgz";
        sha512 = "k/vGaX4/Yla3WzyMCvTQOXYeIHvqOKtnqBduzTHpzpQZzAskKMhZ2K+EnBiSM9zGSoIFeMpXKxa4dYeZIQqewQ==";
      };
    }
    {
      name = "ini___ini_1.3.8.tgz";
      path = fetchurl {
        name = "ini___ini_1.3.8.tgz";
        url  = "https://registry.yarnpkg.com/ini/-/ini-1.3.8.tgz";
        sha512 = "JV/yugV2uzW5iMRSiZAyDtQd+nxtUnjeLt0acNdw98kKLrvuRVyB80tsREOE7yvGVgalhZ6RNXCmEHkUKBKxew==";
      };
    }
    {
      name = "is_docker___is_docker_3.0.0.tgz";
      path = fetchurl {
        name = "is_docker___is_docker_3.0.0.tgz";
        url  = "https://registry.yarnpkg.com/is-docker/-/is-docker-3.0.0.tgz";
        sha512 = "eljcgEDlEns/7AXFosB5K/2nCM4P7FQPkGc/DWLy5rmFEWvZayGrik1d9/QIY5nJ4f9YsVvBkA6kJpHn9rISdQ==";
      };
    }
    {
      name = "is_fullwidth_code_point___is_fullwidth_code_point_3.0.0.tgz";
      path = fetchurl {
        name = "is_fullwidth_code_point___is_fullwidth_code_point_3.0.0.tgz";
        url  = "https://registry.yarnpkg.com/is-fullwidth-code-point/-/is-fullwidth-code-point-3.0.0.tgz";
        sha512 = "zymm5+u+sCsSWyD9qNaejV3DFvhCKclKdizYaJUuHA83RLjb7nSuGnddCHGv0hk+KY7BMAlsWeK4Ueg6EV6XQg==";
      };
    }
    {
      name = "is_in_ssh___is_in_ssh_1.0.0.tgz";
      path = fetchurl {
        name = "is_in_ssh___is_in_ssh_1.0.0.tgz";
        url  = "https://registry.yarnpkg.com/is-in-ssh/-/is-in-ssh-1.0.0.tgz";
        sha512 = "jYa6Q9rH90kR1vKB6NM7qqd1mge3Fx4Dhw5TVlK1MUBqhEOuCagrEHMevNuCcbECmXZ0ThXkRm+Ymr51HwEPAw==";
      };
    }
    {
      name = "is_inside_container___is_inside_container_1.0.0.tgz";
      path = fetchurl {
        name = "is_inside_container___is_inside_container_1.0.0.tgz";
        url  = "https://registry.yarnpkg.com/is-inside-container/-/is-inside-container-1.0.0.tgz";
        sha512 = "KIYLCCJghfHZxqjYBE7rEy0OBuTd5xCHS7tHVgvCLkx7StIoaxwNW3hCALgEUjFfeRk+MG/Qxmp/vtETEF3tRA==";
      };
    }
    {
      name = "is_it_type___is_it_type_5.1.3.tgz";
      path = fetchurl {
        name = "is_it_type___is_it_type_5.1.3.tgz";
        url  = "https://registry.yarnpkg.com/is-it-type/-/is-it-type-5.1.3.tgz";
        sha512 = "AX2uU0HW+TxagTgQXOJY7+2fbFHemC7YFBwN1XqD8qQMKdtfbOC8OC3fUb4s5NU59a3662Dzwto8tWDdZYRXxg==";
      };
    }
    {
      name = "is_wsl___is_wsl_3.1.1.tgz";
      path = fetchurl {
        name = "is_wsl___is_wsl_3.1.1.tgz";
        url  = "https://registry.yarnpkg.com/is-wsl/-/is-wsl-3.1.1.tgz";
        sha512 = "e6rvdUCiQCAuumZslxRJWR/Doq4VpPR82kqclvcS0efgt430SlGIk05vdCN58+VrzgtIcfNODjozVielycD4Sw==";
      };
    }
    {
      name = "istextorbinary___istextorbinary_9.5.0.tgz";
      path = fetchurl {
        name = "istextorbinary___istextorbinary_9.5.0.tgz";
        url  = "https://registry.yarnpkg.com/istextorbinary/-/istextorbinary-9.5.0.tgz";
        sha512 = "5mbUj3SiZXCuRf9fT3ibzbSSEWiy63gFfksmGfdOzujPjW3k+z8WvIBxcJHBoQNlaZaiyB25deviif2+osLmLw==";
      };
    }
    {
      name = "jsonc_parser___jsonc_parser_3.3.1.tgz";
      path = fetchurl {
        name = "jsonc_parser___jsonc_parser_3.3.1.tgz";
        url  = "https://registry.yarnpkg.com/jsonc-parser/-/jsonc-parser-3.3.1.tgz";
        sha512 = "HUgH65KyejrUFPvHFPbqOY0rsFip3Bo5wb4ngvdi1EpCYWUQDC5V+Y7mZws+DLkr4M//zQJoanu1SP+87Dv1oQ==";
      };
    }
    {
      name = "jsonwebtoken___jsonwebtoken_9.0.3.tgz";
      path = fetchurl {
        name = "jsonwebtoken___jsonwebtoken_9.0.3.tgz";
        url  = "https://registry.yarnpkg.com/jsonwebtoken/-/jsonwebtoken-9.0.3.tgz";
        sha512 = "MT/xP0CrubFRNLNKvxJ2BYfy53Zkm++5bX9dtuPbqAeQpTVe0MQTFhao8+Cp//EmJp244xt6Drw/GVEGCUj40g==";
      };
    }
    {
      name = "jwa___jwa_2.0.1.tgz";
      path = fetchurl {
        name = "jwa___jwa_2.0.1.tgz";
        url  = "https://registry.yarnpkg.com/jwa/-/jwa-2.0.1.tgz";
        sha512 = "hRF04fqJIP8Abbkq5NKGN0Bbr3JxlQ+qhZufXVr0DvujKy93ZCbXZMHDL4EOtodSbCWxOqR8MS1tXA5hwqCXDg==";
      };
    }
    {
      name = "jws___jws_4.0.1.tgz";
      path = fetchurl {
        name = "jws___jws_4.0.1.tgz";
        url  = "https://registry.yarnpkg.com/jws/-/jws-4.0.1.tgz";
        sha512 = "EKI/M/yqPncGUUh44xz0PxSidXFr/+r0pA70+gIYhjv+et7yxM+s29Y+VGDkovRofQem0fs7Uvf4+YmAdyRduA==";
      };
    }
    {
      name = "keytar___keytar_7.9.0.tgz";
      path = fetchurl {
        name = "keytar___keytar_7.9.0.tgz";
        url  = "https://registry.yarnpkg.com/keytar/-/keytar-7.9.0.tgz";
        sha512 = "VPD8mtVtm5JNtA2AErl6Chp06JBfy7diFQ7TQQhdpWOl6MrCRB+eRbvAZUsbGQS9kiMq0coJsy0W0vHpDCkWsQ==";
      };
    }
    {
      name = "leven___leven_3.1.0.tgz";
      path = fetchurl {
        name = "leven___leven_3.1.0.tgz";
        url  = "https://registry.yarnpkg.com/leven/-/leven-3.1.0.tgz";
        sha512 = "qsda+H8jTaUaN/x5vzW2rzc+8Rw4TAQ/4KjB46IwK5VH+IlVeeeje/EoZRpiXvIqjFgK84QffqPztGI3VBLG1A==";
      };
    }
    {
      name = "linkify_it___linkify_it_3.0.3.tgz";
      path = fetchurl {
        name = "linkify_it___linkify_it_3.0.3.tgz";
        url  = "https://registry.yarnpkg.com/linkify-it/-/linkify-it-3.0.3.tgz";
        sha512 = "ynTsyrFSdE5oZ/O9GEf00kPngmOfVwazR5GKDq6EYfhlpFug3J2zybX56a2PRRpc9P+FuSoGNAwjlbDs9jJBPQ==";
      };
    }
    {
      name = "lodash.includes___lodash.includes_4.3.0.tgz";
      path = fetchurl {
        name = "lodash.includes___lodash.includes_4.3.0.tgz";
        url  = "https://registry.yarnpkg.com/lodash.includes/-/lodash.includes-4.3.0.tgz";
        sha512 = "W3Bx6mdkRTGtlJISOvVD/lbqjTlPPUDTMnlXZFnVwi9NKJ6tiAk6LVdlhZMm17VZisqhKcgzpO5Wz91PCt5b0w==";
      };
    }
    {
      name = "lodash.isboolean___lodash.isboolean_3.0.3.tgz";
      path = fetchurl {
        name = "lodash.isboolean___lodash.isboolean_3.0.3.tgz";
        url  = "https://registry.yarnpkg.com/lodash.isboolean/-/lodash.isboolean-3.0.3.tgz";
        sha512 = "Bz5mupy2SVbPHURB98VAcw+aHh4vRV5IPNhILUCsOzRmsTmSQ17jIuqopAentWoehktxGd9e/hbIXq980/1QJg==";
      };
    }
    {
      name = "lodash.isinteger___lodash.isinteger_4.0.4.tgz";
      path = fetchurl {
        name = "lodash.isinteger___lodash.isinteger_4.0.4.tgz";
        url  = "https://registry.yarnpkg.com/lodash.isinteger/-/lodash.isinteger-4.0.4.tgz";
        sha512 = "DBwtEWN2caHQ9/imiNeEA5ys1JoRtRfY3d7V9wkqtbycnAmTvRRmbHKDV4a0EYc678/dia0jrte4tjYwVBaZUA==";
      };
    }
    {
      name = "lodash.isnumber___lodash.isnumber_3.0.3.tgz";
      path = fetchurl {
        name = "lodash.isnumber___lodash.isnumber_3.0.3.tgz";
        url  = "https://registry.yarnpkg.com/lodash.isnumber/-/lodash.isnumber-3.0.3.tgz";
        sha512 = "QYqzpfwO3/CWf3XP+Z+tkQsfaLL/EnUlXWVkIk5FUPc4sBdTehEqZONuyRt2P67PXAk+NXmTBcc97zw9t1FQrw==";
      };
    }
    {
      name = "lodash.isplainobject___lodash.isplainobject_4.0.6.tgz";
      path = fetchurl {
        name = "lodash.isplainobject___lodash.isplainobject_4.0.6.tgz";
        url  = "https://registry.yarnpkg.com/lodash.isplainobject/-/lodash.isplainobject-4.0.6.tgz";
        sha512 = "oSXzaWypCMHkPC3NvBEaPHf0KsA5mvPrOPgQWDsbg8n7orZ290M0BmC/jgRZ4vcJ6DTAhjrsSYgdsW/F+MFOBA==";
      };
    }
    {
      name = "lodash.isstring___lodash.isstring_4.0.1.tgz";
      path = fetchurl {
        name = "lodash.isstring___lodash.isstring_4.0.1.tgz";
        url  = "https://registry.yarnpkg.com/lodash.isstring/-/lodash.isstring-4.0.1.tgz";
        sha512 = "0wJxfxH1wgO3GrbuP+dTTk7op+6L41QCXbGINEmD+ny/G/eCqGzxyCsh7159S+mgDDcoarnBw6PC1PS5+wUGgw==";
      };
    }
    {
      name = "lodash.once___lodash.once_4.1.1.tgz";
      path = fetchurl {
        name = "lodash.once___lodash.once_4.1.1.tgz";
        url  = "https://registry.yarnpkg.com/lodash.once/-/lodash.once-4.1.1.tgz";
        sha512 = "Sb487aTOCr9drQVL8pIxOzVhafOjZN9UU54hiN8PU3uAiSV7lx1yYNpbNmex2PK6dSJoNTSJUUswT651yww3Mg==";
      };
    }
    {
      name = "lru_cache___lru_cache_6.0.0.tgz";
      path = fetchurl {
        name = "lru_cache___lru_cache_6.0.0.tgz";
        url  = "https://registry.yarnpkg.com/lru-cache/-/lru-cache-6.0.0.tgz";
        sha512 = "Jo6dJ04CmSjuznwJSS3pUeWmd/H0ffTlkXXgwZi+eq1UCmqQwCh+eLsYOYCwY991i2Fah4h1BEMCx4qThGbsiA==";
      };
    }
    {
      name = "markdown_it___markdown_it_12.3.2.tgz";
      path = fetchurl {
        name = "markdown_it___markdown_it_12.3.2.tgz";
        url  = "https://registry.yarnpkg.com/markdown-it/-/markdown-it-12.3.2.tgz";
        sha512 = "TchMembfxfNVpHkbtriWltGWc+m3xszaRD0CZup7GFFhzIgQqxIfn3eGj1yZpfuflzPvfkt611B2Q/Bsk1YnGg==";
      };
    }
    {
      name = "marked___marked_18.4.1.tgz";
      path = fetchurl {
        name = "marked___marked_18.4.1.tgz";
        url  = "https://registry.yarnpkg.com/marked/-/marked-18.4.1.tgz";
        sha512 = "t0LCLuEv9HH38OZDnLhwUQZ/bwCeg0tK8eY3ssZHKEtiYW0nS5CKWqwETSt/pP6OC46Zwa26S1m5bwbjKTJgPA==";
      };
    }
    {
      name = "math_intrinsics___math_intrinsics_1.1.0.tgz";
      path = fetchurl {
        name = "math_intrinsics___math_intrinsics_1.1.0.tgz";
        url  = "https://registry.yarnpkg.com/math-intrinsics/-/math-intrinsics-1.1.0.tgz";
        sha512 = "/IXtbwEk5HTPyEwyKX6hGkYXxM9nbj64B+ilVJnC/R6B0pH5G4V3b0pVbL7DBj4tkhBAppbQUlf6F6Xl9LHu1g==";
      };
    }
    {
      name = "mdurl___mdurl_1.0.1.tgz";
      path = fetchurl {
        name = "mdurl___mdurl_1.0.1.tgz";
        url  = "https://registry.yarnpkg.com/mdurl/-/mdurl-1.0.1.tgz";
        sha512 = "/sKlQJCBYVY9Ers9hqzKou4H6V5UWc/M59TH2dvkt+84itfnq7uFOMLpOiOS4ujvHP4etln18fmIxA5R5fll0g==";
      };
    }
    {
      name = "meow___meow_14.1.0.tgz";
      path = fetchurl {
        name = "meow___meow_14.1.0.tgz";
        url  = "https://registry.yarnpkg.com/meow/-/meow-14.1.0.tgz";
        sha512 = "EDYo6VlmtnumlcBCbh1gLJ//9jvM/ndXHfVXIFrZVr6fGcwTUyCTFNTLCKuY3ffbK8L/+3Mzqnd58RojiZqHVw==";
      };
    }
    {
      name = "mime___mime_1.6.0.tgz";
      path = fetchurl {
        name = "mime___mime_1.6.0.tgz";
        url  = "https://registry.yarnpkg.com/mime/-/mime-1.6.0.tgz";
        sha512 = "x0Vn8spI+wuJ1O6S7gnbaQg8Pxh4NNHb7KSINmEWKiPE4RKOplvijn+NkmYmmRgP68mc70j2EbeTFRsrswaQeg==";
      };
    }
    {
      name = "mimic_response___mimic_response_3.1.0.tgz";
      path = fetchurl {
        name = "mimic_response___mimic_response_3.1.0.tgz";
        url  = "https://registry.yarnpkg.com/mimic-response/-/mimic-response-3.1.0.tgz";
        sha512 = "z0yWI+4FDrrweS8Zmt4Ej5HdJmky15+L2e6Wgn3+iK5fWzb6T3fhNFq2+MeTRb064c6Wr4N/wv0DzQTjNzHNGQ==";
      };
    }
    {
      name = "minimatch___minimatch_10.2.6.tgz";
      path = fetchurl {
        name = "minimatch___minimatch_10.2.6.tgz";
        url  = "https://registry.yarnpkg.com/minimatch/-/minimatch-10.2.6.tgz";
        sha512 = "vpLQEs+VLCr1nU0BXS07maYoFwlDAH0gngQuuttxIwutDFEMHq2blX+8vpgxDdK3J1PwjCJiep77OitTZ4Ll1A==";
      };
    }
    {
      name = "minimatch___minimatch_3.1.5.tgz";
      path = fetchurl {
        name = "minimatch___minimatch_3.1.5.tgz";
        url  = "https://registry.yarnpkg.com/minimatch/-/minimatch-3.1.5.tgz";
        sha512 = "VgjWUsnnT6n+NUk6eZq77zeFdpW2LWDzP6zFGrCbHXiYNul5Dzqk2HHQ5uFH2DNW5Xbp8+jVzaeNt94ssEEl4w==";
      };
    }
    {
      name = "minimist___minimist_1.2.8.tgz";
      path = fetchurl {
        name = "minimist___minimist_1.2.8.tgz";
        url  = "https://registry.yarnpkg.com/minimist/-/minimist-1.2.8.tgz";
        sha512 = "2yyAR8qBkN3YuheJanUpWC5U3bb5osDywNB8RzDVlDwDHbocAJveqqj1u8+SVD7jkWT4yvsHCpWqqWqAxb0zCA==";
      };
    }
    {
      name = "mkdirp_classic___mkdirp_classic_0.5.3.tgz";
      path = fetchurl {
        name = "mkdirp_classic___mkdirp_classic_0.5.3.tgz";
        url  = "https://registry.yarnpkg.com/mkdirp-classic/-/mkdirp-classic-0.5.3.tgz";
        sha512 = "gKLcREMhtuZRwRAfqP3RFW+TK4JqApVBtOIftVgjuABpAtpxhPGaDcfvbhNvD0B8iD1oUr/txX35NjcaY6Ns/A==";
      };
    }
    {
      name = "ms___ms_2.1.3.tgz";
      path = fetchurl {
        name = "ms___ms_2.1.3.tgz";
        url  = "https://registry.yarnpkg.com/ms/-/ms-2.1.3.tgz";
        sha512 = "6FlzubTLZG3J2a/NVCAleEhjzq5oxgHyaCU9yYXvcLsvoVaHJq/s5xXI6/XXP6tz7R9xAOtHnSO/tXtF3WRTlA==";
      };
    }
    {
      name = "mute_stream___mute_stream_2.0.0.tgz";
      path = fetchurl {
        name = "mute_stream___mute_stream_2.0.0.tgz";
        url  = "https://registry.yarnpkg.com/mute-stream/-/mute-stream-2.0.0.tgz";
        sha512 = "WWdIxpyjEn+FhQJQQv9aQAYlHoNVdzIzUySNV1gHUPDSdZJ3yZn7pAAbQcV7B56Mvu881q9FZV+0Vx2xC44VWA==";
      };
    }
    {
      name = "mute_stream___mute_stream_0.0.8.tgz";
      path = fetchurl {
        name = "mute_stream___mute_stream_0.0.8.tgz";
        url  = "https://registry.yarnpkg.com/mute-stream/-/mute-stream-0.0.8.tgz";
        sha512 = "nnbWWOkoWyUsTjKrhgD0dcz22mdkSnpYqbEjIm2nhwhuxlSkpywJmBo8h0ZqJdkp73mb90SssHkN4rsRaBAfAA==";
      };
    }
    {
      name = "napi_build_utils___napi_build_utils_2.0.0.tgz";
      path = fetchurl {
        name = "napi_build_utils___napi_build_utils_2.0.0.tgz";
        url  = "https://registry.yarnpkg.com/napi-build-utils/-/napi-build-utils-2.0.0.tgz";
        sha512 = "GEbrYkbfF7MoNaoh2iGG84Mnf/WZfB0GdGEsM8wz7Expx/LlWf5U8t9nvJKXSp3qr5IsEbK04cBGhol/KwOsWA==";
      };
    }
    {
      name = "node_abi___node_abi_3.104.0.tgz";
      path = fetchurl {
        name = "node_abi___node_abi_3.104.0.tgz";
        url  = "https://registry.yarnpkg.com/node-abi/-/node-abi-3.104.0.tgz";
        sha512 = "J2lVAHTQ8v1J7hl2k1eX70d/Fm+HE1EyUes2dOew59JgBlAW6NB7DABI8kdrgRPehhepJd18p1ivekA8BF7AOg==";
      };
    }
    {
      name = "node_addon_api___node_addon_api_4.3.0.tgz";
      path = fetchurl {
        name = "node_addon_api___node_addon_api_4.3.0.tgz";
        url  = "https://registry.yarnpkg.com/node-addon-api/-/node-addon-api-4.3.0.tgz";
        sha512 = "73sE9+3UaLYYFmDsFZnqCInzPyh3MqIwZO9cw58yIqAZhONrrabrYyYe3TuIqtIiOuTXVhsGau8hcrhhwSsDIQ==";
      };
    }
    {
      name = "nth_check___nth_check_2.1.1.tgz";
      path = fetchurl {
        name = "nth_check___nth_check_2.1.1.tgz";
        url  = "https://registry.yarnpkg.com/nth-check/-/nth-check-2.1.1.tgz";
        sha512 = "lqjrjmaOoAnWfMmBPL+XNnynZh2+swxiX3WUE0s4yEHI6m+AwrK2UZOimIRl3X/4QctVqS8AiZjFqyOGrMXb/w==";
      };
    }
    {
      name = "object_inspect___object_inspect_1.14.0.tgz";
      path = fetchurl {
        name = "object_inspect___object_inspect_1.14.0.tgz";
        url  = "https://registry.yarnpkg.com/object-inspect/-/object-inspect-1.14.0.tgz";
        sha512 = "IVgHNlp/jwQX271+Xzoq9LZNTWXxZK+cEOrGBOBxXNbn7fapnZ+Ts6TVMgNOuAezwG2wdtnMX97tTPK6VEnuOQ==";
      };
    }
    {
      name = "object_keys___object_keys_1.1.1.tgz";
      path = fetchurl {
        name = "object_keys___object_keys_1.1.1.tgz";
        url  = "https://registry.yarnpkg.com/object-keys/-/object-keys-1.1.1.tgz";
        sha512 = "NuAESUOUMrlIXOfHKzD6bpPu3tYt3xvjNdRIQ+FeT0lNb4K8WR70CaDxhuNguS2XG+GjkyMwOzsN5ZktImfhLA==";
      };
    }
    {
      name = "once___once_1.4.0.tgz";
      path = fetchurl {
        name = "once___once_1.4.0.tgz";
        url  = "https://registry.yarnpkg.com/once/-/once-1.4.0.tgz";
        sha512 = "lNaJgI+2Q5URQBkccEKHTQOPaXdUxnZZElQTZY0MFUAuaEqe1E+Nyvgdz/aIyNi6Z9MzO5dv1H8n58/GELp3+w==";
      };
    }
    {
      name = "open___open_11.0.4.tgz";
      path = fetchurl {
        name = "open___open_11.0.4.tgz";
        url  = "https://registry.yarnpkg.com/open/-/open-11.0.4.tgz";
        sha512 = "++Zlftm0kVLPmzC06t6epuWmcRMDbI4z5P3NNX979WA/k23+NtSOynEGzsVfZwguKw2mi5umVgnBlJQMwRz4Pg==";
      };
    }
    {
      name = "ovsx___ovsx_1.4.0.tgz";
      path = fetchurl {
        name = "ovsx___ovsx_1.4.0.tgz";
        url  = "https://registry.yarnpkg.com/ovsx/-/ovsx-1.4.0.tgz";
        sha512 = "QrbKEXh9EEaDfZ8kojxtsRkJTXXdhX4zH3gweANSbonDlMF69vDjLm0cYQFQOExlVAQ+0A0F5CATawTG/iN4iw==";
      };
    }
    {
      name = "parse_semver___parse_semver_1.1.1.tgz";
      path = fetchurl {
        name = "parse_semver___parse_semver_1.1.1.tgz";
        url  = "https://registry.yarnpkg.com/parse-semver/-/parse-semver-1.1.1.tgz";
        sha512 = "Eg1OuNntBMH0ojvEKSrvDSnwLmvVuUOSdylH/pSCPNMIspLlweJyIWXCE+k/5hm3cj/EBUYwmWkjhBALNP4LXQ==";
      };
    }
    {
      name = "parse5_htmlparser2_tree_adapter___parse5_htmlparser2_tree_adapter_7.1.0.tgz";
      path = fetchurl {
        name = "parse5_htmlparser2_tree_adapter___parse5_htmlparser2_tree_adapter_7.1.0.tgz";
        url  = "https://registry.yarnpkg.com/parse5-htmlparser2-tree-adapter/-/parse5-htmlparser2-tree-adapter-7.1.0.tgz";
        sha512 = "ruw5xyKs6lrpo9x9rCZqZZnIUntICjQAd0Wsmp396Ul9lN/h+ifgVV1x1gZHi8euej6wTfpqX8j+BFQxF0NS/g==";
      };
    }
    {
      name = "parse5_parser_stream___parse5_parser_stream_7.1.2.tgz";
      path = fetchurl {
        name = "parse5_parser_stream___parse5_parser_stream_7.1.2.tgz";
        url  = "https://registry.yarnpkg.com/parse5-parser-stream/-/parse5-parser-stream-7.1.2.tgz";
        sha512 = "JyeQc9iwFLn5TbvvqACIF/VXG6abODeB3Fwmv/TGdLk2LfbWkaySGY72at4+Ty7EkPZj854u4CrICqNk2qIbow==";
      };
    }
    {
      name = "parse5___parse5_7.3.0.tgz";
      path = fetchurl {
        name = "parse5___parse5_7.3.0.tgz";
        url  = "https://registry.yarnpkg.com/parse5/-/parse5-7.3.0.tgz";
        sha512 = "IInvU7fabl34qmi9gY8XOVxhYyMyuH2xUNpb2q8/Y+7552KlejkRvqvD19nMoUW/uQGGbqNpA6Tufu5FL5BZgw==";
      };
    }
    {
      name = "parse5___parse5_8.1.1.tgz";
      path = fetchurl {
        name = "parse5___parse5_8.1.1.tgz";
        url  = "https://registry.yarnpkg.com/parse5/-/parse5-8.1.1.tgz";
        sha512 = "EcR/6WDcU7b2N3vQSxKALCk9lXGtUMQxXio008OEMBE0kavu/7JLfBEeFPzi43nMqVDSbEn3QCK+BMCc9zO//w==";
      };
    }
    {
      name = "path_is_absolute___path_is_absolute_1.0.1.tgz";
      path = fetchurl {
        name = "path_is_absolute___path_is_absolute_1.0.1.tgz";
        url  = "https://registry.yarnpkg.com/path-is-absolute/-/path-is-absolute-1.0.1.tgz";
        sha512 = "AVbw3UJ2e9bq64vSaS9Am0fje1Pa8pbGqTTsmXfaIiMpnr5DlDhfJOuLj9Sf95ZPVDAUerDfEk88MPmPe7UCQg==";
      };
    }
    {
      name = "pend___pend_1.2.0.tgz";
      path = fetchurl {
        name = "pend___pend_1.2.0.tgz";
        url  = "https://registry.yarnpkg.com/pend/-/pend-1.2.0.tgz";
        sha512 = "F3asv42UuXchdzt+xXqfW1OGlVBe+mxa2mqI0pg5yAHZPvFmY3Y6drSf/GQ1A86WgWEN9Kzh/WrgKa6iGcHXLg==";
      };
    }
    {
      name = "picomatch___picomatch_4.0.7.tgz";
      path = fetchurl {
        name = "picomatch___picomatch_4.0.7.tgz";
        url  = "https://registry.yarnpkg.com/picomatch/-/picomatch-4.0.7.tgz";
        sha512 = "qcJu88Q2IWqJsDD529JKMdwGm/dvInW4HvQnRwiH9JtihJvzGOscDtHE3x1pBKeUOTysQ8kVmLnJ2kJu7yhcGA==";
      };
    }
    {
      name = "powershell_utils___powershell_utils_0.2.1.tgz";
      path = fetchurl {
        name = "powershell_utils___powershell_utils_0.2.1.tgz";
        url  = "https://registry.yarnpkg.com/powershell-utils/-/powershell-utils-0.2.1.tgz";
        sha512 = "C+y9x90UElAddDZmV4qOx9W53B61PO7cIqWz2dQsWlwswuq4mr8NEwytdGKboYbQlGZ3awrkTeNvcZiZNHnQ8A==";
      };
    }
    {
      name = "prebuild_install___prebuild_install_7.1.3.tgz";
      path = fetchurl {
        name = "prebuild_install___prebuild_install_7.1.3.tgz";
        url  = "https://registry.yarnpkg.com/prebuild-install/-/prebuild-install-7.1.3.tgz";
        sha512 = "8Mf2cbV7x1cXPUILADGI3wuhfqWvtiLA1iclTDbFRZkgRQS0NqsPZphna9V+HyTEadheuPmjaJMsbzKQFOzLug==";
      };
    }
    {
      name = "proper_lockfile___proper_lockfile_4.1.2.tgz";
      path = fetchurl {
        name = "proper_lockfile___proper_lockfile_4.1.2.tgz";
        url  = "https://registry.yarnpkg.com/proper-lockfile/-/proper-lockfile-4.1.2.tgz";
        sha512 = "TjNPblN4BwAWMXU8s9AEz4JmQxnD1NNL7bNOY/AKUzyamc379FWASUhc/K1pL2noVb+XmZKLL68cjzLsiOAMaA==";
      };
    }
    {
      name = "pump___pump_3.0.4.tgz";
      path = fetchurl {
        name = "pump___pump_3.0.4.tgz";
        url  = "https://registry.yarnpkg.com/pump/-/pump-3.0.4.tgz";
        sha512 = "VS7sjc6KR7e1ukRFhQSY5LM2uBWAUPiOPa/A3mkKmiMwSmRFUITt0xuj+/lesgnCv+dPIEYlkzrcyXgquIHMcA==";
      };
    }
    {
      name = "qs___qs_6.17.1.tgz";
      path = fetchurl {
        name = "qs___qs_6.17.1.tgz";
        url  = "https://registry.yarnpkg.com/qs/-/qs-6.17.1.tgz";
        sha512 = "jd3COkaKVgGUW+ZHyEHCG9bH7RoaaiWuMgzsIBjUMVjLAaWGWpoUAVwljVvBHxRu/2qEHnadLGZrkutYUBPQJA==";
      };
    }
    {
      name = "rc___rc_1.2.8.tgz";
      path = fetchurl {
        name = "rc___rc_1.2.8.tgz";
        url  = "https://registry.yarnpkg.com/rc/-/rc-1.2.8.tgz";
        sha512 = "y3bGgqKj3QBdxLbLkomlohkvsA8gdAiUQlSBJnBhfn+BPxg4bc62d8TcBW15wavDfgexCgccckhcZvywyQYPOw==";
      };
    }
    {
      name = "read___read_1.0.7.tgz";
      path = fetchurl {
        name = "read___read_1.0.7.tgz";
        url  = "https://registry.yarnpkg.com/read/-/read-1.0.7.tgz";
        sha512 = "rSOKNYUmaxy0om1BNjMN4ezNT6VKK+2xF4GBhc81mkH7L60i6dp8qPYrkndNLT3QPphoII3maL9PVC9XmhHwVQ==";
      };
    }
    {
      name = "readable_stream___readable_stream_3.6.2.tgz";
      path = fetchurl {
        name = "readable_stream___readable_stream_3.6.2.tgz";
        url  = "https://registry.yarnpkg.com/readable-stream/-/readable-stream-3.6.2.tgz";
        sha512 = "9u/sniCrY3D5WdsERHzHE4G2YCXqoG5FTHUiCC4SIbr6XcLZBY05ya9EKjYek9O5xOAwjGq+1JdGBAS7Q9ScoA==";
      };
    }
    {
      name = "retry___retry_0.12.0.tgz";
      path = fetchurl {
        name = "retry___retry_0.12.0.tgz";
        url  = "https://registry.yarnpkg.com/retry/-/retry-0.12.0.tgz";
        sha512 = "9LkiTwjUh6rT555DtE9rTX+BKByPfrMzEAtnlEtdEwr3Nkffwiihqe2bWADg+OQRjt9gl6ICdmB/ZFDCGAtSow==";
      };
    }
    {
      name = "run_applescript___run_applescript_7.1.0.tgz";
      path = fetchurl {
        name = "run_applescript___run_applescript_7.1.0.tgz";
        url  = "https://registry.yarnpkg.com/run-applescript/-/run-applescript-7.1.0.tgz";
        sha512 = "DPe5pVFaAsinSaV6QjQ6gdiedWDcRCbUuiQfQa2wmWV7+xC9bGulGI8+TdRmoFkAPaBXk8CrAbnlY2ISniJ47Q==";
      };
    }
    {
      name = "safe_buffer___safe_buffer_5.2.1.tgz";
      path = fetchurl {
        name = "safe_buffer___safe_buffer_5.2.1.tgz";
        url  = "https://registry.yarnpkg.com/safe-buffer/-/safe-buffer-5.2.1.tgz";
        sha512 = "rp3So07KcdmmKbGvgaNxQSJr7bGVSVk5S9Eq1F+ppbRo70+YeaDxkw5Dd8NPN+GD6bjnYm2VuPuCXmpuYvmCXQ==";
      };
    }
    {
      name = "safer_buffer___safer_buffer_2.1.2.tgz";
      path = fetchurl {
        name = "safer_buffer___safer_buffer_2.1.2.tgz";
        url  = "https://registry.yarnpkg.com/safer-buffer/-/safer-buffer-2.1.2.tgz";
        sha512 = "YZo3K82SD7Riyi0E1EQPojLz7kpepnSQI9IyPbHHg1XXXevb5dJI7tpyN2ADxGcQbHG7vcyRHk0cbwqcQriUtg==";
      };
    }
    {
      name = "sax___sax_1.6.1.tgz";
      path = fetchurl {
        name = "sax___sax_1.6.1.tgz";
        url  = "https://registry.yarnpkg.com/sax/-/sax-1.6.1.tgz";
        sha512 = "42tBVwLWnaQvW5zc4HbZrTuWccECCZfBi92FDuwtqxasH+JbPB3/FOKb1m222K42R4WxuxzzMsTswfzgtSu64Q==";
      };
    }
    {
      name = "semver___semver_5.7.3.tgz";
      path = fetchurl {
        name = "semver___semver_5.7.3.tgz";
        url  = "https://registry.yarnpkg.com/semver/-/semver-5.7.3.tgz";
        sha512 = "kM18BPOqTi0+TB68703/GJRpAML5Me+IDQsR1J26YB3EFKKNEyHIVZuWDX7+WKQB3tHwDwgk24BfhdpWUbytvQ==";
      };
    }
    {
      name = "semver___semver_7.8.6.tgz";
      path = fetchurl {
        name = "semver___semver_7.8.6.tgz";
        url  = "https://registry.yarnpkg.com/semver/-/semver-7.8.6.tgz";
        sha512 = "9lpSSU4Mly3mrtruwLs1eLK6+gzbzqeBFwRNjIjE+9LuDpWdYctrQlQ3ej1Ilgi7gknpsTRnPoLP8DpCHqHIJw==";
      };
    }
    {
      name = "side_channel_list___side_channel_list_1.0.1.tgz";
      path = fetchurl {
        name = "side_channel_list___side_channel_list_1.0.1.tgz";
        url  = "https://registry.yarnpkg.com/side-channel-list/-/side-channel-list-1.0.1.tgz";
        sha512 = "mjn/0bi/oUURjc5Xl7IaWi/OJJJumuoJFQJfDDyO46+hBWsfaVM65TBHq2eoZBhzl9EchxOijpkbRC8SVBQU0w==";
      };
    }
    {
      name = "side_channel_map___side_channel_map_1.0.1.tgz";
      path = fetchurl {
        name = "side_channel_map___side_channel_map_1.0.1.tgz";
        url  = "https://registry.yarnpkg.com/side-channel-map/-/side-channel-map-1.0.1.tgz";
        sha512 = "VCjCNfgMsby3tTdo02nbjtM/ewra6jPHmpThenkTYh8pG9ucZ/1P8So4u4FGBek/BjpOVsDCMoLA/iuBKIFXRA==";
      };
    }
    {
      name = "side_channel_weakmap___side_channel_weakmap_1.0.2.tgz";
      path = fetchurl {
        name = "side_channel_weakmap___side_channel_weakmap_1.0.2.tgz";
        url  = "https://registry.yarnpkg.com/side-channel-weakmap/-/side-channel-weakmap-1.0.2.tgz";
        sha512 = "WPS/HvHQTYnHisLo9McqBHOJk2FkHO/tlpvldyrnem4aeQp4hai3gythswg6p01oSoTl58rcpiFAjF2br2Ak2A==";
      };
    }
    {
      name = "side_channel___side_channel_1.1.1.tgz";
      path = fetchurl {
        name = "side_channel___side_channel_1.1.1.tgz";
        url  = "https://registry.yarnpkg.com/side-channel/-/side-channel-1.1.1.tgz";
        sha512 = "6x6dK6zJdpTzF4sQeNYxwtvBzf6Eg4GtlesS94HOvTudUeyK2WXAaIfmDgsyslYrRBeFIlsi54AYsFGUuhmvrQ==";
      };
    }
    {
      name = "signal_exit___signal_exit_3.0.7.tgz";
      path = fetchurl {
        name = "signal_exit___signal_exit_3.0.7.tgz";
        url  = "https://registry.yarnpkg.com/signal-exit/-/signal-exit-3.0.7.tgz";
        sha512 = "wnD2ZE+l+SPC/uoS0vXeE9L1+0wuaMqKlfz9AMUo38JsyLSBWSFcHR1Rri62LZc12vLr1gb3jl7iwQhgwpAbGQ==";
      };
    }
    {
      name = "signal_exit___signal_exit_4.1.0.tgz";
      path = fetchurl {
        name = "signal_exit___signal_exit_4.1.0.tgz";
        url  = "https://registry.yarnpkg.com/signal-exit/-/signal-exit-4.1.0.tgz";
        sha512 = "bzyZ1e88w9O1iNJbKnOlvYTrWPDl46O1bG0D3XInv+9tkPrxrN8jUUTiFlDkkmKWgn1M6CfIA13SuGqOa9Korw==";
      };
    }
    {
      name = "simple_concat___simple_concat_1.0.1.tgz";
      path = fetchurl {
        name = "simple_concat___simple_concat_1.0.1.tgz";
        url  = "https://registry.yarnpkg.com/simple-concat/-/simple-concat-1.0.1.tgz";
        sha512 = "cSFtAPtRhljv69IK0hTVZQ+OfE9nePi/rtJmw5UjHeVyVroEqJXP1sFztKUy1qU+xvz3u/sfYJLa947b7nAN2Q==";
      };
    }
    {
      name = "simple_get___simple_get_4.0.1.tgz";
      path = fetchurl {
        name = "simple_get___simple_get_4.0.1.tgz";
        url  = "https://registry.yarnpkg.com/simple-get/-/simple-get-4.0.1.tgz";
        sha512 = "brv7p5WgH0jmQJr1ZDDfKDOSeWWg+OVypG99A/5vYGPqJ6pxiaHLy8nxtFjBA7oMa01ebA9gfh1uMCFqOuXxvA==";
      };
    }
    {
      name = "simple_invariant___simple_invariant_2.0.1.tgz";
      path = fetchurl {
        name = "simple_invariant___simple_invariant_2.0.1.tgz";
        url  = "https://registry.yarnpkg.com/simple-invariant/-/simple-invariant-2.0.1.tgz";
        sha512 = "1sbhsxqI+I2tqlmjbz99GXNmZtr6tKIyEgGGnJw/MKGblalqk/XoOYYFJlBzTKZCxx8kLaD3FD5s9BEEjx5Pyg==";
      };
    }
    {
      name = "string_width___string_width_4.2.3.tgz";
      path = fetchurl {
        name = "string_width___string_width_4.2.3.tgz";
        url  = "https://registry.yarnpkg.com/string-width/-/string-width-4.2.3.tgz";
        sha512 = "wKyQRQpjJ0sIp62ErSZdGsjMJWsap5oRNihHhu6G7JVO/9jIB6UyevL+tXuOqrng8j/cxKTWyWUwvSTriiZz/g==";
      };
    }
    {
      name = "string_decoder___string_decoder_1.4.0.tgz";
      path = fetchurl {
        name = "string_decoder___string_decoder_1.4.0.tgz";
        url  = "https://registry.yarnpkg.com/string_decoder/-/string_decoder-1.4.0.tgz";
        sha512 = "r8azg21Y67ckRmeG0hHol5CeDXMs4ZFkFT6eXMO39hX7khvJcopBcYTCeWZ0rQXkMoPh8lVdbjmsOMGL8krxRQ==";
      };
    }
    {
      name = "strip_ansi___strip_ansi_6.0.1.tgz";
      path = fetchurl {
        name = "strip_ansi___strip_ansi_6.0.1.tgz";
        url  = "https://registry.yarnpkg.com/strip-ansi/-/strip-ansi-6.0.1.tgz";
        sha512 = "Y38VPSHcqkFrCpFnQ9vuSXmquuv5oXOKpGeT6aGrr3o3Gc9AlVa6JBfUSOCnbxGGZF+/0ooI7KrPuUSztUdU5A==";
      };
    }
    {
      name = "strip_json_comments___strip_json_comments_2.0.1.tgz";
      path = fetchurl {
        name = "strip_json_comments___strip_json_comments_2.0.1.tgz";
        url  = "https://registry.yarnpkg.com/strip-json-comments/-/strip-json-comments-2.0.1.tgz";
        sha512 = "4gB8na07fecVVkOI6Rs4e7T6NOTki5EmL7TUduTs6bu3EdnSycntVJ4re8kgZA+wx9IueI2Y11bfbgwtzuE0KQ==";
      };
    }
    {
      name = "structured_source___structured_source_4.0.0.tgz";
      path = fetchurl {
        name = "structured_source___structured_source_4.0.0.tgz";
        url  = "https://registry.yarnpkg.com/structured-source/-/structured-source-4.0.0.tgz";
        sha512 = "qGzRFNJDjFieQkl/sVOI2dUjHKRyL9dAJi2gCPGJLbJHBIkyOHxjuocpIEfbLioX+qSJpvbYdT49/YCdMznKxA==";
      };
    }
    {
      name = "supports_color___supports_color_5.5.0.tgz";
      path = fetchurl {
        name = "supports_color___supports_color_5.5.0.tgz";
        url  = "https://registry.yarnpkg.com/supports-color/-/supports-color-5.5.0.tgz";
        sha512 = "QjVjwdXIt408MIiAqCX4oUKsgU2EqAGzs2Ppkm4aQYbjm+ZEWEcW4SfFNTr4uMNZma0ey4f5lgLrkB0aX0QMow==";
      };
    }
    {
      name = "tar_fs___tar_fs_2.1.6.tgz";
      path = fetchurl {
        name = "tar_fs___tar_fs_2.1.6.tgz";
        url  = "https://registry.yarnpkg.com/tar-fs/-/tar-fs-2.1.6.tgz";
        sha512 = "vsdruOmnweDIXJXWpfc5aszWMVOj6qFI+dXxNuprh6Kt+WrGJh1MQL/2xYUEzI3EX86o9b2Rop8ziIF5Ol/UoQ==";
      };
    }
    {
      name = "tar_stream___tar_stream_2.2.0.tgz";
      path = fetchurl {
        name = "tar_stream___tar_stream_2.2.0.tgz";
        url  = "https://registry.yarnpkg.com/tar-stream/-/tar-stream-2.2.0.tgz";
        sha512 = "ujeqbceABgwMZxEJnk2HDY2DlnUZ+9oEcb1KzTVfYHio0UE6dG71n60d8D2I4qNvleWrrXpmjpt7vZeF1LnMZQ==";
      };
    }
    {
      name = "textextensions___textextensions_6.11.0.tgz";
      path = fetchurl {
        name = "textextensions___textextensions_6.11.0.tgz";
        url  = "https://registry.yarnpkg.com/textextensions/-/textextensions-6.11.0.tgz";
        sha512 = "tXJwSr9355kFJI3lbCkPpUH5cP8/M0GGy2xLO34aZCjMXBaK3SoPnZwr/oWmo1FdCnELcs4npdCIOFtq9W3ruQ==";
      };
    }
    {
      name = "tinyglobby___tinyglobby_0.2.17.tgz";
      path = fetchurl {
        name = "tinyglobby___tinyglobby_0.2.17.tgz";
        url  = "https://registry.yarnpkg.com/tinyglobby/-/tinyglobby-0.2.17.tgz";
        sha512 = "wXR/dYpcqKmfWpEdZjiKJOwCNFndD0DMnrW/cYjVGttEkBfVgcLFHoNrlj47mjOVic9yyNu65alsgF4NQyTa2g==";
      };
    }
    {
      name = "tmp___tmp_0.2.7.tgz";
      path = fetchurl {
        name = "tmp___tmp_0.2.7.tgz";
        url  = "https://registry.yarnpkg.com/tmp/-/tmp-0.2.7.tgz";
        sha512 = "e0votIpp4Uo2AJYSzVHV6xCcawuiez3DzqDAbrTc3YxBkplN6e+dM13ZeIcZnDg/QpSuU2zfZ3rzwY8ukEnaXw==";
      };
    }
    {
      name = "tslib___tslib_2.9.1.tgz";
      path = fetchurl {
        name = "tslib___tslib_2.9.1.tgz";
        url  = "https://registry.yarnpkg.com/tslib/-/tslib-2.9.1.tgz";
        sha512 = "a4Ux9VKuIMHsOS7ENbEq6hK2ZGYIT27Rtl0E4eD9KqwxhKiQeMZE/9xb3IdYwWaSOyIBQLExhQgXDTYoiCxnWA==";
      };
    }
    {
      name = "tunnel_agent___tunnel_agent_0.6.0.tgz";
      path = fetchurl {
        name = "tunnel_agent___tunnel_agent_0.6.0.tgz";
        url  = "https://registry.yarnpkg.com/tunnel-agent/-/tunnel-agent-0.6.0.tgz";
        sha512 = "McnNiV1l8RYeY8tBgEpuodCC1mLUdbSN+CYBL7kJsJNInOP8UjDDEwdk6Mw60vdLLrr5NHKZhMAOSrR2NZuQ+w==";
      };
    }
    {
      name = "tunnel___tunnel_0.0.6.tgz";
      path = fetchurl {
        name = "tunnel___tunnel_0.0.6.tgz";
        url  = "https://registry.yarnpkg.com/tunnel/-/tunnel-0.0.6.tgz";
        sha512 = "1h/Lnq9yajKY2PEbBadPXj3VxsDDu844OnaAo52UVmIzIvwwtBPIuNvkjuzBlTWpfJyUbG3ez0KSBibQkj4ojg==";
      };
    }
    {
      name = "typed_rest_client___typed_rest_client_1.8.11.tgz";
      path = fetchurl {
        name = "typed_rest_client___typed_rest_client_1.8.11.tgz";
        url  = "https://registry.yarnpkg.com/typed-rest-client/-/typed-rest-client-1.8.11.tgz";
        sha512 = "5UvfMpd1oelmUPRbbaVnq+rHP7ng2cE4qoQkQeAqxRL6PklkxsM0g32/HL0yfvruK6ojQ5x8EE+HF4YV6DtuCA==";
      };
    }
    {
      name = "uc.micro___uc.micro_1.0.6.tgz";
      path = fetchurl {
        name = "uc.micro___uc.micro_1.0.6.tgz";
        url  = "https://registry.yarnpkg.com/uc.micro/-/uc.micro-1.0.6.tgz";
        sha512 = "8Y75pvTYkLJW2hWQHXxoqRgV7qb9B+9vFEtidML+7koHUFapnVJAZ6cKs+Qjz5Aw3aZWHMC6u0wJE3At+nSGwA==";
      };
    }
    {
      name = "underscore___underscore_1.13.8.tgz";
      path = fetchurl {
        name = "underscore___underscore_1.13.8.tgz";
        url  = "https://registry.yarnpkg.com/underscore/-/underscore-1.13.8.tgz";
        sha512 = "DXtD3ZtEQzc7M8m4cXotyHR+FAS18C64asBYY5vqZexfYryNNnDc02W4hKg3rdQuqOYas1jkseX0+nZXjTXnvQ==";
      };
    }
    {
      name = "undici___undici_7.30.5.tgz";
      path = fetchurl {
        name = "undici___undici_7.30.5.tgz";
        url  = "https://registry.yarnpkg.com/undici/-/undici-7.30.5.tgz";
        sha512 = "i3Q7zyqV+qOwVSWUtILr0mXTQt0oUevFobbyCKiQ2MZKgYufbel4+RtdTcfvFt89g0kIaLkTzuYsNZNrUNnwHA==";
      };
    }
    {
      name = "url_join___url_join_4.0.1.tgz";
      path = fetchurl {
        name = "url_join___url_join_4.0.1.tgz";
        url  = "https://registry.yarnpkg.com/url-join/-/url-join-4.0.1.tgz";
        sha512 = "jk1+QP6ZJqyOiuEI9AEWQfju/nB2Pw466kbA0LEZljHwKeMgd9WrAEgEGxjPDD2+TNbbb37rTyhEfrCXfuKXnA==";
      };
    }
    {
      name = "util_deprecate___util_deprecate_1.0.2.tgz";
      path = fetchurl {
        name = "util_deprecate___util_deprecate_1.0.2.tgz";
        url  = "https://registry.yarnpkg.com/util-deprecate/-/util-deprecate-1.0.2.tgz";
        sha512 = "EPD5q1uXyFxJpCrLnCc1nHnq3gOa6DZBocAIiI2TaSCA7VCJ1UJDMagCzIkXNsUYfD1daK//LTEQ8xiIbrHtcw==";
      };
    }
    {
      name = "version_range___version_range_4.15.0.tgz";
      path = fetchurl {
        name = "version_range___version_range_4.15.0.tgz";
        url  = "https://registry.yarnpkg.com/version-range/-/version-range-4.15.0.tgz";
        sha512 = "Ck0EJbAGxHwprkzFO966t4/5QkRuzh+/I1RxhLgUKKwEn+Cd8NwM60mE3AqBZg5gYODoXW0EFsQvbZjRlvdqbg==";
      };
    }
    {
      name = "vsce___vsce_2.15.0.tgz";
      path = fetchurl {
        name = "vsce___vsce_2.15.0.tgz";
        url  = "https://registry.yarnpkg.com/vsce/-/vsce-2.15.0.tgz";
        sha512 = "P8E9LAZvBCQnoGoizw65JfGvyMqNGlHdlUXD1VAuxtvYAaHBKLBdKPnpy60XKVDAkQCfmMu53g+gq9FM+ydepw==";
      };
    }
    {
      name = "whatwg_encoding___whatwg_encoding_3.1.1.tgz";
      path = fetchurl {
        name = "whatwg_encoding___whatwg_encoding_3.1.1.tgz";
        url  = "https://registry.yarnpkg.com/whatwg-encoding/-/whatwg-encoding-3.1.1.tgz";
        sha512 = "6qN4hJdMwfYBtE3YBTTHhoeuUrDBPZmbQaxWAqSALV/MeEnR5z1xd8UKud2RAkFoPkmB+hli1TZSnyi84xz1vQ==";
      };
    }
    {
      name = "whatwg_mimetype___whatwg_mimetype_4.0.0.tgz";
      path = fetchurl {
        name = "whatwg_mimetype___whatwg_mimetype_4.0.0.tgz";
        url  = "https://registry.yarnpkg.com/whatwg-mimetype/-/whatwg-mimetype-4.0.0.tgz";
        sha512 = "QaKxh0eNIi2mE9p2vEdzfagOKHCcj1pJ56EEHGQOVxp8r9/iszLUUV7v89x9O1p/T+NlTM5W7jW6+cz4Fq1YVg==";
      };
    }
    {
      name = "wrap_ansi___wrap_ansi_6.2.0.tgz";
      path = fetchurl {
        name = "wrap_ansi___wrap_ansi_6.2.0.tgz";
        url  = "https://registry.yarnpkg.com/wrap-ansi/-/wrap-ansi-6.2.0.tgz";
        sha512 = "r6lPcBGxZXlIcymEu7InxDMhdW0KDxpLgoFLcguasxCaJ/SOIZwINatK9KY/tf+ZrlywOKU0UDj3ATXUBfxJXA==";
      };
    }
    {
      name = "wrappy___wrappy_1.0.2.tgz";
      path = fetchurl {
        name = "wrappy___wrappy_1.0.2.tgz";
        url  = "https://registry.yarnpkg.com/wrappy/-/wrappy-1.0.2.tgz";
        sha512 = "l4Sp/DRseor9wL6EvV2+TuQn63dMkPjZ/sp9XkghTEbV9KlPS1xUsZ3u7/IQO4wxtcFB4bgpQPRcR3QCvezPcQ==";
      };
    }
    {
      name = "wsl_utils___wsl_utils_1.0.1.tgz";
      path = fetchurl {
        name = "wsl_utils___wsl_utils_1.0.1.tgz";
        url  = "https://registry.yarnpkg.com/wsl-utils/-/wsl-utils-1.0.1.tgz";
        sha512 = "c16PKLIRxBYpR3jSWsdS7SFp0COm5SOQdiFjY818dYFHJbMGuLBszpF07LBWmOS1uzrHa9VGdynsEgoeKy0oOQ==";
      };
    }
    {
      name = "xml2js___xml2js_0.4.23.tgz";
      path = fetchurl {
        name = "xml2js___xml2js_0.4.23.tgz";
        url  = "https://registry.yarnpkg.com/xml2js/-/xml2js-0.4.23.tgz";
        sha512 = "ySPiMjM0+pLDftHgXY4By0uswI3SPKLDw/i3UXbnO8M/p28zqexCUoPmQFrYD+/1BzhGJSs2i1ERWKJAtiLrug==";
      };
    }
    {
      name = "xml2js___xml2js_0.5.0.tgz";
      path = fetchurl {
        name = "xml2js___xml2js_0.5.0.tgz";
        url  = "https://registry.yarnpkg.com/xml2js/-/xml2js-0.5.0.tgz";
        sha512 = "drPFnkQJik/O+uPKpqSgr22mpuFHqKdbS835iAQrUC73L2F5WkboIRd63ai/2Yg6I1jzifPFKH2NTK+cfglkIA==";
      };
    }
    {
      name = "xmlbuilder___xmlbuilder_11.0.1.tgz";
      path = fetchurl {
        name = "xmlbuilder___xmlbuilder_11.0.1.tgz";
        url  = "https://registry.yarnpkg.com/xmlbuilder/-/xmlbuilder-11.0.1.tgz";
        sha512 = "fDlsI/kFEx7gLvbecc0/ohLG50fugQp8ryHzMTuW9vSa1GJ0XYWKnhsUx7oie3G98+r56aTQIUB4kht42R3JvA==";
      };
    }
    {
      name = "yallist___yallist_4.0.0.tgz";
      path = fetchurl {
        name = "yallist___yallist_4.0.0.tgz";
        url  = "https://registry.yarnpkg.com/yallist/-/yallist-4.0.0.tgz";
        sha512 = "3wdGidZyq5PB084XLES5TpOSRA3wjXAlIWMhum2kRcv/41Sn2emQ0dycQW4uZXLejwKvg6EsvbdlVL+FYEct7A==";
      };
    }
    {
      name = "yauzl_promise___yauzl_promise_4.0.0.tgz";
      path = fetchurl {
        name = "yauzl_promise___yauzl_promise_4.0.0.tgz";
        url  = "https://registry.yarnpkg.com/yauzl-promise/-/yauzl-promise-4.0.0.tgz";
        sha512 = "/HCXpyHXJQQHvFq9noqrjfa/WpQC2XYs3vI7tBiAi4QiIU1knvYhZGaO1QPjwIVMdqflxbmwgMXtYeaRiAE0CA==";
      };
    }
    {
      name = "yauzl___yauzl_2.10.0.tgz";
      path = fetchurl {
        name = "yauzl___yauzl_2.10.0.tgz";
        url  = "https://registry.yarnpkg.com/yauzl/-/yauzl-2.10.0.tgz";
        sha512 = "p4a9I6X6nu6IhoGmBqAcbJy1mlC4j27vEPZX9F4L4/vZT3Lyq1VkFHw/V/PUcB9Buo+DG3iHkT0x3Qya58zc3g==";
      };
    }
    {
      name = "yauzl___yauzl_3.4.0.tgz";
      path = fetchurl {
        name = "yauzl___yauzl_3.4.0.tgz";
        url  = "https://registry.yarnpkg.com/yauzl/-/yauzl-3.4.0.tgz";
        sha512 = "jIH9yLR9wqr0wOS0TpBvo/g/2UgZH5qePVbjgRliiF0BYvOZyaBknKsF+x9Iht0O6sqgnB93rCICdOZFecJuDw==";
      };
    }
    {
      name = "yazl___yazl_2.5.1.tgz";
      path = fetchurl {
        name = "yazl___yazl_2.5.1.tgz";
        url  = "https://registry.yarnpkg.com/yazl/-/yazl-2.5.1.tgz";
        sha512 = "phENi2PLiHnHb6QBVot+dJnaAZ0xosj7p3fWl+znIjBDlnMI2PsZCJZ306BPTFOaHf5qdDEI8x5qFrSOBN5vrw==";
      };
    }
    {
      name = "yoctocolors_cjs___yoctocolors_cjs_2.1.3.tgz";
      path = fetchurl {
        name = "yoctocolors_cjs___yoctocolors_cjs_2.1.3.tgz";
        url  = "https://registry.yarnpkg.com/yoctocolors-cjs/-/yoctocolors-cjs-2.1.3.tgz";
        sha512 = "U/PBtDf35ff0D8X8D0jfdzHYEPFxAI7jJlxZXwCSez5M3190m+QobIfh+sWDWSHMCWWJN2AWamkegn6vr6YBTw==";
      };
    }
  ];
}
