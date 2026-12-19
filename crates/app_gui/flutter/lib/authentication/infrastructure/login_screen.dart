import 'package:bloc_signals_flutter/bloc_signals_flutter.dart';
import 'package:material_ui/material_ui.dart';
import 'package:go_router/go_router.dart';
import 'package:sam_bridge/routing/infrastructure/routes.dart';
import 'package:sam_bridge/authentication/infrastructure/auth_presenter.dart';
import 'package:sam_bridge/design_system/infrastructure/error_panel.dart';
import 'package:sam_bridge/design_system/infrastructure/loading_indicator.dart';
import 'package:sam_bridge/rust/authentication/adapters/auth_state.dart';
import 'package:sam_bridge/rust/errors/adapters/error_report.dart';
import 'package:sam_bridge/errors/infrastructure/error_message.dart';
import 'package:sam_bridge/l10n/l10n.dart';

class LoginScreen extends StatelessWidget {
  const LoginScreen({super.key});

  @override
  Widget build(BuildContext context) {
    return BlocSignalListener<AuthPresenter, AuthState>(
      listener: (BuildContext context, AuthState state) {
        if (state case AuthState_SignedIn(:final notRemembered)) {
          if (notRemembered case final report?) {
            _warnNotRemembered(context, report);
          }
          context.go(Routes.students);
        }
      },
      child: BlocSignalBuilder<AuthPresenter, AuthState>(
        builder: (BuildContext context, AuthState state) => switch (state) {
          AuthState_SignedOut() => const _LoginFormCard(),
          AuthState_Loading() => const LoadingIndicator(),
          AuthState_SignedIn() => const Center(
            child: Icon(Icons.check_rounded),
          ),
          AuthState_MissingFields() => _LoginFormCard(
            errorMessage: context.l10n.loginMissingFields,
          ),
          AuthState_Unauthorized() => _LoginFormCard(
            errorMessage: context.l10n.loginUnauthorized,
          ),
          AuthState_Failure(:final report) => _LoginFormCard(
            errorMessage: context.l10n.errorMessage(report.kind),
            errorDetails: report.details,
          ),
        },
      ),
    );
  }
}

void _warnNotRemembered(BuildContext context, ErrorReportDto report) {
  final ScaffoldMessengerState messenger = ScaffoldMessenger.of(context);
  final String confirmation = context.l10n.detailsCopied;

  messenger.showSnackBar(
    SnackBar(
      content: Text(context.l10n.loginNotRemembered),
      action: SnackBarAction(
        label: context.l10n.copyDetails,
        onPressed: () => copyDetails(
          messenger,
          details: report.details,
          confirmation: confirmation,
        ),
      ),
    ),
  );
}

final class _LoginFormCard extends StatefulWidget {
  final String? errorMessage;
  final String errorDetails;

  const _LoginFormCard({this.errorMessage, this.errorDetails = ''});

  @override
  State<_LoginFormCard> createState() => _LoginFormCardState();
}

final class _LoginFormCardState extends State<_LoginFormCard> {
  final TextEditingController _email = TextEditingController();
  final TextEditingController _password = TextEditingController();
  bool _obscurePassword = true;

  @override
  void dispose() {
    _email.dispose();
    _password.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Center(
      child: SingleChildScrollView(
        padding: const EdgeInsets.all(24.0),
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 400),
          child: Card(
            elevation: 2,
            child: Padding(
              padding: const EdgeInsets.fromLTRB(32, 40, 32, 32),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  _LoginHeader(title: context.l10n.loginTitle),
                  if (widget.errorMessage case final message?)
                    _LoginError(message: message, details: widget.errorDetails),
                  const SizedBox(height: 28),
                  TextField(
                    controller: _email,
                    decoration: InputDecoration(
                      labelText: context.l10n.loginEmail,
                      prefixIcon: const Icon(Icons.person),
                    ),
                    textInputAction: TextInputAction.next,
                  ),
                  const SizedBox(height: 16),
                  _PasswordField(
                    controller: _password,
                    obscured: _obscurePassword,
                    onToggleObscured: () =>
                        setState(() => _obscurePassword = !_obscurePassword),
                    onSubmitted: () => _submit(context),
                  ),
                  const SizedBox(height: 32),
                  _SubmitButton(
                    label: context.l10n.loginSubmit,
                    onPressed: () => _submit(context),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }

  void _submit(BuildContext context) {
    FocusScope.of(context).unfocus();
    context.read<AuthPresenter>().rust.logIn(
      email: _email.text,
      password: _password.text,
    );
  }
}

final class _LoginHeader extends StatelessWidget {
  final String title;

  const _LoginHeader({required this.title});

  @override
  Widget build(BuildContext context) {
    final ColorScheme colors = Theme.of(context).colorScheme;

    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        CircleAvatar(
          radius: 32,
          backgroundColor: colors.primaryContainer,
          child: Icon(
            Icons.lock_person,
            size: 32,
            color: colors.onPrimaryContainer,
          ),
        ),
        const SizedBox(height: 20),
        Text(
          title,
          textAlign: TextAlign.center,
          style: Theme.of(context).textTheme.headlineSmall,
        ),
      ],
    );
  }
}

final class _LoginError extends StatelessWidget {
  final String message;
  final String details;

  const _LoginError({required this.message, required this.details});

  @override
  Widget build(BuildContext context) {
    final ColorScheme colors = Theme.of(context).colorScheme;

    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        const SizedBox(height: 16),
        Container(
          width: double.infinity,
          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
          decoration: BoxDecoration(
            color: colors.errorContainer,
            borderRadius: BorderRadius.circular(10),
          ),
          child: Text(
            message,
            style: TextStyle(color: colors.onErrorContainer),
            textAlign: TextAlign.center,
          ),
        ),
        if (details.isNotEmpty) TechnicalDetails(details: details),
      ],
    );
  }
}

final class _PasswordField extends StatelessWidget {
  final TextEditingController controller;
  final bool obscured;
  final VoidCallback onToggleObscured;
  final VoidCallback onSubmitted;

  const _PasswordField({
    required this.controller,
    required this.obscured,
    required this.onToggleObscured,
    required this.onSubmitted,
  });

  @override
  Widget build(BuildContext context) {
    return TextField(
      controller: controller,
      obscureText: obscured,
      decoration: InputDecoration(
        labelText: context.l10n.loginPassword,
        prefixIcon: const Icon(Icons.key),
        suffixIcon: IconButton(
          tooltip: obscured
              ? context.l10n.loginShowPassword
              : context.l10n.loginHidePassword,
          icon: Icon(
            obscured
                ? Icons.visibility_outlined
                : Icons.visibility_off_outlined,
          ),
          onPressed: onToggleObscured,
        ),
      ),
      textInputAction: TextInputAction.done,
      onSubmitted: (_) => onSubmitted(),
    );
  }
}

final class _SubmitButton extends StatelessWidget {
  final String label;
  final VoidCallback onPressed;

  const _SubmitButton({required this.label, required this.onPressed});

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      width: double.infinity,
      height: 48,
      child: FilledButton(
        style: FilledButton.styleFrom(
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(12),
          ),
        ),
        onPressed: onPressed,
        child: Text(label),
      ),
    );
  }
}
