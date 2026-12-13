// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'auth_state.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$AuthState {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is AuthState);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'AuthState()';
}


}

/// @nodoc
class $AuthStateCopyWith<$Res>  {
$AuthStateCopyWith(AuthState _, $Res Function(AuthState) __);
}


/// Adds pattern-matching-related methods to [AuthState].
extension AuthStatePatterns on AuthState {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( AuthState_SignedOut value)?  signedOut,TResult Function( AuthState_Loading value)?  loading,TResult Function( AuthState_SignedIn value)?  signedIn,TResult Function( AuthState_MissingFields value)?  missingFields,TResult Function( AuthState_Unauthorized value)?  unauthorized,TResult Function( AuthState_Failure value)?  failure,required TResult orElse(),}){
final _that = this;
switch (_that) {
case AuthState_SignedOut() when signedOut != null:
return signedOut(_that);case AuthState_Loading() when loading != null:
return loading(_that);case AuthState_SignedIn() when signedIn != null:
return signedIn(_that);case AuthState_MissingFields() when missingFields != null:
return missingFields(_that);case AuthState_Unauthorized() when unauthorized != null:
return unauthorized(_that);case AuthState_Failure() when failure != null:
return failure(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( AuthState_SignedOut value)  signedOut,required TResult Function( AuthState_Loading value)  loading,required TResult Function( AuthState_SignedIn value)  signedIn,required TResult Function( AuthState_MissingFields value)  missingFields,required TResult Function( AuthState_Unauthorized value)  unauthorized,required TResult Function( AuthState_Failure value)  failure,}){
final _that = this;
switch (_that) {
case AuthState_SignedOut():
return signedOut(_that);case AuthState_Loading():
return loading(_that);case AuthState_SignedIn():
return signedIn(_that);case AuthState_MissingFields():
return missingFields(_that);case AuthState_Unauthorized():
return unauthorized(_that);case AuthState_Failure():
return failure(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( AuthState_SignedOut value)?  signedOut,TResult? Function( AuthState_Loading value)?  loading,TResult? Function( AuthState_SignedIn value)?  signedIn,TResult? Function( AuthState_MissingFields value)?  missingFields,TResult? Function( AuthState_Unauthorized value)?  unauthorized,TResult? Function( AuthState_Failure value)?  failure,}){
final _that = this;
switch (_that) {
case AuthState_SignedOut() when signedOut != null:
return signedOut(_that);case AuthState_Loading() when loading != null:
return loading(_that);case AuthState_SignedIn() when signedIn != null:
return signedIn(_that);case AuthState_MissingFields() when missingFields != null:
return missingFields(_that);case AuthState_Unauthorized() when unauthorized != null:
return unauthorized(_that);case AuthState_Failure() when failure != null:
return failure(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  signedOut,TResult Function()?  loading,TResult Function( ErrorReportDto? notRemembered)?  signedIn,TResult Function()?  missingFields,TResult Function()?  unauthorized,TResult Function( ErrorReportDto report)?  failure,required TResult orElse(),}) {final _that = this;
switch (_that) {
case AuthState_SignedOut() when signedOut != null:
return signedOut();case AuthState_Loading() when loading != null:
return loading();case AuthState_SignedIn() when signedIn != null:
return signedIn(_that.notRemembered);case AuthState_MissingFields() when missingFields != null:
return missingFields();case AuthState_Unauthorized() when unauthorized != null:
return unauthorized();case AuthState_Failure() when failure != null:
return failure(_that.report);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  signedOut,required TResult Function()  loading,required TResult Function( ErrorReportDto? notRemembered)  signedIn,required TResult Function()  missingFields,required TResult Function()  unauthorized,required TResult Function( ErrorReportDto report)  failure,}) {final _that = this;
switch (_that) {
case AuthState_SignedOut():
return signedOut();case AuthState_Loading():
return loading();case AuthState_SignedIn():
return signedIn(_that.notRemembered);case AuthState_MissingFields():
return missingFields();case AuthState_Unauthorized():
return unauthorized();case AuthState_Failure():
return failure(_that.report);}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  signedOut,TResult? Function()?  loading,TResult? Function( ErrorReportDto? notRemembered)?  signedIn,TResult? Function()?  missingFields,TResult? Function()?  unauthorized,TResult? Function( ErrorReportDto report)?  failure,}) {final _that = this;
switch (_that) {
case AuthState_SignedOut() when signedOut != null:
return signedOut();case AuthState_Loading() when loading != null:
return loading();case AuthState_SignedIn() when signedIn != null:
return signedIn(_that.notRemembered);case AuthState_MissingFields() when missingFields != null:
return missingFields();case AuthState_Unauthorized() when unauthorized != null:
return unauthorized();case AuthState_Failure() when failure != null:
return failure(_that.report);case _:
  return null;

}
}

}

/// @nodoc


class AuthState_SignedOut extends AuthState {
  const AuthState_SignedOut(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is AuthState_SignedOut);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'AuthState.signedOut()';
}


}




/// @nodoc


class AuthState_Loading extends AuthState {
  const AuthState_Loading(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is AuthState_Loading);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'AuthState.loading()';
}


}




/// @nodoc


class AuthState_SignedIn extends AuthState {
  const AuthState_SignedIn({this.notRemembered}): super._();
  

 final  ErrorReportDto? notRemembered;

/// Create a copy of AuthState
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$AuthState_SignedInCopyWith<AuthState_SignedIn> get copyWith => _$AuthState_SignedInCopyWithImpl<AuthState_SignedIn>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is AuthState_SignedIn&&(identical(other.notRemembered, notRemembered) || other.notRemembered == notRemembered));
}


@override
int get hashCode {
    return Object.hash(runtimeType,notRemembered);
}

@override
String toString() {
    return 'AuthState.signedIn(notRemembered: $notRemembered)';
}


}

/// @nodoc
abstract mixin class $AuthState_SignedInCopyWith<$Res> implements $AuthStateCopyWith<$Res> {
  factory $AuthState_SignedInCopyWith(AuthState_SignedIn value, $Res Function(AuthState_SignedIn) _then) = _$AuthState_SignedInCopyWithImpl;
@useResult
$Res call({
 ErrorReportDto? notRemembered
});




}
/// @nodoc
class _$AuthState_SignedInCopyWithImpl<$Res>
    implements $AuthState_SignedInCopyWith<$Res> {
  _$AuthState_SignedInCopyWithImpl(this._self, this._then);

  final AuthState_SignedIn _self;
  final $Res Function(AuthState_SignedIn) _then;

/// Create a copy of AuthState
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? notRemembered = freezed,}) {
  return _then(AuthState_SignedIn(
notRemembered: freezed == notRemembered ? _self.notRemembered : notRemembered // ignore: cast_nullable_to_non_nullable
as ErrorReportDto?,
  ));
}


}

/// @nodoc


class AuthState_MissingFields extends AuthState {
  const AuthState_MissingFields(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is AuthState_MissingFields);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'AuthState.missingFields()';
}


}




/// @nodoc


class AuthState_Unauthorized extends AuthState {
  const AuthState_Unauthorized(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is AuthState_Unauthorized);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'AuthState.unauthorized()';
}


}




/// @nodoc


class AuthState_Failure extends AuthState {
  const AuthState_Failure({required this.report}): super._();
  

 final  ErrorReportDto report;

/// Create a copy of AuthState
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$AuthState_FailureCopyWith<AuthState_Failure> get copyWith => _$AuthState_FailureCopyWithImpl<AuthState_Failure>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is AuthState_Failure&&(identical(other.report, report) || other.report == report));
}


@override
int get hashCode {
    return Object.hash(runtimeType,report);
}

@override
String toString() {
    return 'AuthState.failure(report: $report)';
}


}

/// @nodoc
abstract mixin class $AuthState_FailureCopyWith<$Res> implements $AuthStateCopyWith<$Res> {
  factory $AuthState_FailureCopyWith(AuthState_Failure value, $Res Function(AuthState_Failure) _then) = _$AuthState_FailureCopyWithImpl;
@useResult
$Res call({
 ErrorReportDto report
});




}
/// @nodoc
class _$AuthState_FailureCopyWithImpl<$Res>
    implements $AuthState_FailureCopyWith<$Res> {
  _$AuthState_FailureCopyWithImpl(this._self, this._then);

  final AuthState_Failure _self;
  final $Res Function(AuthState_Failure) _then;

/// Create a copy of AuthState
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? report = null,}) {
  return _then(AuthState_Failure(
report: null == report ? _self.report : report // ignore: cast_nullable_to_non_nullable
as ErrorReportDto,
  ));
}


}

// dart format on
